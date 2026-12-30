// Builds Couch Commander in a Cloudflare Container whenever main changes, keeps
// the results in R2, and hands them out.
//
//   POST /check                                GitHub calls this after a push
//   GET  /                                     list of builds
//   GET  /install                              install script for the mini PC
//   GET  /latest                               newest good build number
//   GET  /builds/<n>/couchcommander.tar.gz     a build
//   GET  /builds/<n>/log.txt                   what happened during it
import { DurableObject, WorkerEntrypoint } from "cloudflare:workers";
import installScript from "./install.sh";

const FILE = /^\/(\d+\/(?:couchcommander\.tar\.gz|log\.txt))$/;

interface Env {
  REPO: string;
  BUILDER: DurableObjectNamespace<Builder>;
  BUILDS: R2Bucket;
}
interface Build {
  number: number;
  commit: string;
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

  // Runs a whole build. If Cloudflare restarts us halfway, it calls this again,
  // and we go back to waiting for the container.
  override async alarm(): Promise<void> {
    const container = this.ctx.container!;
    let current = await this.ctx.storage.get<Build>("current");
    if (!current) {
      const commit = await newestCommit(this.env.REPO);
      const tries = (await this.builds()).filter((b) => b.commit === commit);
      if (tries.length >= 5 || tries.some((b) => !b.interrupted)) return;

      const number = ((await this.ctx.storage.get<number>("number")) ?? 0) + 1;
      current = { number, commit, started: Date.now() };
      await this.ctx.storage.put({ number, current });
      try {
        await container.interceptOutboundHttp("storage.internal", this.ctx.exports.Storage({ props: { number } }));
        container.start({
          image: container.images.base,
          instance: "standard-4",
          enableInternet: true,
          env: { REPO: this.env.REPO, COMMIT: commit, BUILD: String(number) },
        });
      } catch (error) {
        console.error("Container did not start", error);
      }
    }
    // Rejects when the build fails. What the container saved says how it went.
    if (container.running) await container.monitor().catch((error) => console.error(error));

    const [file, log] = await Promise.all(
      ["couchcommander.tar.gz", "log.txt"].map((name) => this.env.BUILDS.head(`${current.number}/${name}`)),
    );
    const build: Build = { ...current, ended: Date.now(), ok: file !== null, interrupted: !file && !log };
    await this.ctx.storage.put("builds", [build, ...(await this.builds())].slice(0, 100));
    await this.ctx.storage.delete("current");
  }

  async builds(): Promise<Build[]> {
    return (await this.ctx.storage.get<Build[]>("builds")) ?? [];
  }

  async status(): Promise<{ current?: Build; builds: Build[] }> {
    return { current: await this.ctx.storage.get<Build>("current"), builds: await this.builds() };
  }
}

// What the container reaches at http://storage.internal. It can only save the
// files of its own build.
export class Storage extends WorkerEntrypoint<Env, { number: number }> {
  override async fetch(request: Request): Promise<Response> {
    const name = new URL(request.url).pathname;
    if (request.method !== "PUT" || !FILE.test(`/${this.ctx.props.number}${name}`)) {
      return new Response("Not found", { status: 404 });
    }
    await this.env.BUILDS.put(this.ctx.props.number + name, await request.arrayBuffer());
    return new Response("Saved");
  }
}

// Asks GitHub the way git does, which needs no account or key
async function newestCommit(repo: string): Promise<string> {
  const answer = await fetch(`${repo}.git/info/refs?service=git-upload-pack`, {
    headers: { "User-Agent": "git/couchcommander" },
  });
  const commit = (await answer.text()).match(/([0-9a-f]{40}) refs\/heads\/main\n/);
  if (!answer.ok || !commit) throw new Error(`GitHub answered ${answer.status}`);
  return commit[1];
}

function page({ current, builds }: { current?: Build; builds: Build[] }, origin: string, repo: string): string {
  const newest = builds.find((b) => b.ok)?.number;
  const row = (b: Build) => {
    const result = !b.ended ? "Building now" : b.ok ? "Good" : b.interrupted ? "Interrupted" : "Failed";
    const links = [
      b.ok && `<a href="/builds/${b.number}/couchcommander.tar.gz">Download</a>`,
      b.ended && !b.interrupted && `<a href="/builds/${b.number}/log.txt">Log</a>`,
    ];
    return `<tr><td>${b.number}${b.number === newest ? " (newest)" : ""}</td><td>${result}</td>
      <td><a href="${repo}/commit/${b.commit}">${b.commit.slice(0, 7)}</a></td>
      <td>${new Date(b.started).toISOString().slice(0, 16).replace("T", " ")}</td>
      <td>${links.filter(Boolean).join(" ")}</td></tr>`;
  };
  const rows = [...(current ? [current] : []), ...builds].map(row).join("");
  return `<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width"><title>Couch Commander builds</title>
<style>
  :root { color-scheme: light dark }
  body { font: 16px/1.5 system-ui, sans-serif; max-width: 44rem; margin: 2rem auto; padding: 0 1rem }
  pre { overflow-x: auto; padding: .75rem; border: 1px solid #8886; border-radius: .5rem }
  div { overflow-x: auto } table { border-collapse: collapse; width: 100% }
  td, th { text-align: left; padding: .5rem .75rem .5rem 0; border-bottom: 1px solid #8884; white-space: nowrap }
</style>
<h1>Couch Commander builds</h1>
<p>To install on the mini PC:</p><pre>curl -fsSL ${origin}/install | sh</pre>
<div><table><tr><th>Build</th><th>Result</th><th>Commit</th><th>Started (UTC)</th><th></th></tr>${rows}</table></div>
${rows ? "" : "<p>No builds yet. The first one starts within 10 minutes.</p>"}</html>`;
}

export default {
  async fetch(request, env): Promise<Response> {
    const { pathname, origin } = new URL(request.url);
    const builder = env.BUILDER.getByName("main");
    if (request.method === "POST" && pathname === "/check") {
      await builder.check();
      return new Response("Checking for something new to build\n", { status: 202 });
    }
    if (request.method !== "GET") return new Response("Not found\n", { status: 404 });

    if (pathname === "/") {
      return new Response(page(await builder.status(), origin, env.REPO), {
        headers: { "Content-Type": "text/html; charset=utf-8" },
      });
    }
    if (pathname === "/install") return new Response(installScript.replaceAll("ORIGIN", origin));
    if (pathname === "/latest") {
      const newest = (await builder.status()).builds.find((b) => b.ok);
      return newest ? new Response(`${newest.number}\n`) : new Response("No builds yet\n", { status: 404 });
    }
    const file = pathname.startsWith("/builds/") && pathname.slice("/builds".length).match(FILE);
    const saved = file && (await env.BUILDS.get(file[1]));
    if (!saved) return new Response("Not found\n", { status: 404 });
    const type = pathname.endsWith(".txt") ? "text/plain; charset=utf-8" : "application/gzip";
    return new Response(saved.body, { headers: { "Content-Type": type } });
  },

  // Catches anything the GitHub call missed
  async scheduled(_event, env): Promise<void> {
    await env.BUILDER.getByName("main").check();
  },
} satisfies ExportedHandler<Env>;
