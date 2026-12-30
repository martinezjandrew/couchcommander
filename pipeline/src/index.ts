// Builds Couch OS in a Cloudflare Container whenever main or NixOS changes, and
// tells the mini PC which version is safe to install.
//
//   POST /check                GitHub calls this after a push
//   GET  /                     list of builds
//   GET  /latest               newest good version: our commit, then NixOS's
//   GET  /cache/...            the finished hub and remote, the way Nix wants them
//   GET  /builds/<n>/log.txt   what happened during a build
import { DurableObject, WorkerEntrypoint } from "cloudflare:workers";
import logo from "../../assets/logo.svg";

const CACHE = /^\/cache\/(?:[0-9a-z]+\.narinfo|nar\/[0-9a-z]+\.nar(?:\.[0-9a-z]+)?)$/;
const LOG = /^\/builds\/\d+\/log\.txt$/;
const MINUTE = 60_000;

interface Env {
  REPO: string;
  NIXOS: string;
  BUILDER: DurableObjectNamespace<Builder>;
  BUILDS: R2Bucket;
}
interface Build {
  number: number;
  commit: string;
  nixpkgs: string;
  started: number;
  ended?: number;
  ok?: boolean;
  // The container went away, rather than the build failing
  interrupted?: boolean;
}

// There is one of these, so builds run one at a time
export class Builder extends DurableObject<Env> {
  // Safe for anyone to call: it only ever builds the newest commit on main, and
  // each commit once. During a build this queues one more look for afterwards.
  async check(): Promise<void> {
    if ((await this.ctx.storage.getAlarm()) === null) await this.ctx.storage.setAlarm(Date.now());
  }

  // Starts a build, or keeps waiting for the one that runs. Alarms may take 15
  // minutes at most, so a long build takes several.
  override async alarm(): Promise<void> {
    const container = this.ctx.container!;
    let current = await this.ctx.storage.get<Build>("current");
    if (!current) {
      const next = await this.next();
      if (!next) return;
      const number = ((await this.ctx.storage.get<number>("number")) ?? 0) + 1;
      current = { number, ...next, started: Date.now() };
      await this.ctx.storage.put({ number, current });
      try {
        await container.interceptOutboundHttp("storage.internal", this.ctx.exports.Storage({ props: { number } }));
        container.start({
          image: container.images.base,
          instance: "standard-4",
          enableInternet: true,
          env: { REPO: this.env.REPO, COMMIT: next.commit, NIXPKGS: next.nixpkgs },
        });
      } catch (error) {
        console.error("Container did not start", error);
      }
    }
    if (container.running) {
      // Rejects when the build fails. What the container saved says how it went.
      const ended = container.monitor().catch((error) => console.error(error));
      const waited = await Promise.race([ended.then(() => false), scheduler.wait(10 * MINUTE).then(() => true)]);
      if (waited) return this.ctx.storage.setAlarm(Date.now());
    }

    const [ok, log] = await Promise.all(
      ["ok", "log.txt"].map((name) => this.env.BUILDS.head(`builds/${current.number}/${name}`)),
    );
    const build: Build = { ...current, ended: Date.now(), ok: ok !== null, interrupted: !ok && !log };
    await this.ctx.storage.put("builds", [build, ...(await this.builds())].slice(0, 100));
    await this.ctx.storage.delete("current");
  }

  // A new commit builds right away, a new NixOS once a day. Each combination
  // builds once, unless it got interrupted.
  private async next(): Promise<{ commit: string; nixpkgs: string } | undefined> {
    const [commit, nixpkgs] = await Promise.all([newestCommit(this.env.REPO), newestNixos(this.env.NIXOS)]);
    const builds = await this.builds();
    const tries = builds.filter((b) => b.commit === commit && b.nixpkgs === nixpkgs);
    if (tries.length >= 5 || tries.some((b) => !b.interrupted)) return;
    const last = builds.find((b) => !b.interrupted);
    if (last?.commit === commit && Date.now() - last.started < 20 * 60 * MINUTE) return;
    return { commit, nixpkgs };
  }

  async builds(): Promise<Build[]> {
    return (await this.ctx.storage.get<Build[]>("builds")) ?? [];
  }

  async status(): Promise<{ current?: Build; builds: Build[] }> {
    return { current: await this.ctx.storage.get<Build>("current"), builds: await this.builds() };
  }
}

// What the container reaches at http://storage.internal. It can report on its own
// build and add to the cache, but not change what is already there.
export class Storage extends WorkerEntrypoint<Env, { number: number }> {
  override async fetch(request: Request): Promise<Response> {
    const { pathname } = new URL(request.url);
    if (request.method !== "PUT") return new Response("Not found", { status: 404 });
    if (pathname === "/ok" || pathname === "/log.txt") {
      await this.env.BUILDS.put(`builds/${this.ctx.props.number}${pathname}`, await request.arrayBuffer());
    } else if (CACHE.test(pathname)) {
      const file = await request.arrayBuffer();
      if (!(await this.env.BUILDS.head(pathname.slice(1)))) await this.env.BUILDS.put(pathname.slice(1), file);
    } else {
      return new Response("Not found", { status: 404 });
    }
    return new Response("Saved");
  }
}

// Asks GitHub the way git does, which needs no account or key
async function newestCommit(repo: string): Promise<string> {
  const answer = await fetch(`https://github.com/${repo}.git/info/refs?service=git-upload-pack`, {
    headers: { "User-Agent": "git/couchcommander" },
  });
  const commit = (await answer.text()).match(/([0-9a-f]{40}) refs\/heads\/main\n/);
  if (!answer.ok || !commit) throw new Error(`GitHub answered ${answer.status}`);
  return commit[1];
}

async function newestNixos(url: string): Promise<string> {
  const answer = await fetch(url);
  const commit = (await answer.text()).trim();
  if (!answer.ok || !/^[0-9a-f]{40}$/.test(commit)) throw new Error(`NixOS answered ${answer.status}`);
  return commit;
}

function page({ current, builds }: { current?: Build; builds: Build[] }, repo: string): string {
  const newest = builds.find((b) => b.ok)?.number;
  const row = (b: Build) => {
    const result = !b.ended ? "Building now" : b.ok ? "Good" : b.interrupted ? "Interrupted" : "Failed";
    const log = b.ended && !b.interrupted ? `<a href="/builds/${b.number}/log.txt">Log</a>` : "";
    return `<tr><td>${b.number}${b.number === newest ? " (newest)" : ""}</td><td>${result}</td>
      <td><a href="https://github.com/${repo}/commit/${b.commit}">${b.commit.slice(0, 7)}</a></td>
      <td>${b.nixpkgs.slice(0, 7)}</td>
      <td>${new Date(b.started).toISOString().slice(0, 16).replace("T", " ")}</td>
      <td>${log}</td></tr>`;
  };
  const rows = [...(current ? [current] : []), ...builds].map(row).join("");
  return `<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width"><title>Couch OS builds</title>
<link rel="icon" href="/logo.svg">
<style>
  :root { color-scheme: light dark }
  body { font: 16px/1.5 system-ui, sans-serif; max-width: 44rem; margin: 2rem auto; padding: 0 1rem }
  div { overflow-x: auto } table { border-collapse: collapse; width: 100% }
  h1 { margin-top: 0 }
  td, th { text-align: left; padding: .5rem .75rem .5rem 0; border-bottom: 1px solid #8884; white-space: nowrap }
</style>
<img src="/logo.svg" alt="" width="120"><h1>Couch OS builds</h1>
<div><table><tr><th>Build</th><th>Result</th><th>Commit</th><th>NixOS</th><th>Started (UTC)</th><th></th></tr>${rows}</table></div>
${rows ? "" : "<p>No builds yet. The first one starts within 10 minutes.</p>"}</html>`;
}

export default {
  async fetch(request, env): Promise<Response> {
    const { pathname } = new URL(request.url);
    const builder = env.BUILDER.getByName("main");
    if (request.method === "POST" && pathname === "/check") {
      await builder.check();
      return new Response("Checking for something new to build\n", { status: 202 });
    }
    if (request.method !== "GET") return new Response("Not found\n", { status: 404 });

    if (pathname === "/") {
      return new Response(page(await builder.status(), env.REPO), {
        headers: { "Content-Type": "text/html; charset=utf-8" },
      });
    }
    if (pathname === "/logo.svg") return new Response(logo, { headers: { "Content-Type": "image/svg+xml" } });
    if (pathname === "/latest") {
      const newest = (await builder.status()).builds.find((b) => b.ok);
      if (!newest) return new Response("No builds yet\n", { status: 404 });
      return new Response(`${newest.commit} ${newest.nixpkgs}\n`);
    }
    if (pathname === "/cache/nix-cache-info") return new Response("StoreDir: /nix/store\nWantMassQuery: 1\nPriority: 50\n");
    const saved = CACHE.test(pathname) || LOG.test(pathname) ? await env.BUILDS.get(pathname.slice(1)) : null;
    if (!saved) return new Response("Not found\n", { status: 404 });
    const type = pathname.includes("/nar/") ? "application/octet-stream" : "text/plain; charset=utf-8";
    return new Response(saved.body, { headers: { "Content-Type": type } });
  },

  // Catches anything the GitHub call missed
  async scheduled(_event, env): Promise<void> {
    await env.BUILDER.getByName("main").check();
  },
} satisfies ExportedHandler<Env>;
