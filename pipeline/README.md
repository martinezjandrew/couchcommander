# Build pipeline

Builds Couch OS in a Cloudflare Container, so the mini PC only installs versions that
are known to build, and doesn't have to compile anything big itself.

    merge to main --> GitHub calls /check --> Worker --> container runs run.sh
                                                              |
    mini PC  <-- couch-update <-- Worker  <------------------ R2

- **What it builds:** the hub and the remote with their tests, then the whole system
  around them. It keeps only those two programs. The rest comes ready-made from NixOS.
- **When:** right after a merge, and at most once a day when NixOS itself has updates.
  Every 10 minutes it also looks for itself, in case GitHub's call got lost.
- **One at a time.** Merges that land during a build go into the next one.
- **A failed build changes nothing:** the mini PC stays on the newest good one.
- **No keys or passwords.** `/check` is open, but can only build the newest `main`,
  once. The downloads are public, like the code.

Not here yet: the USB image.

## Set it up, once

Containers need the Workers Paid plan. Cloudflare builds and deploys this folder by
itself.

1. In the Cloudflare dashboard, open R2, turn it on, and make a bucket called
   `couchcommander-builds`.
2. Go to Workers & Pages, create a Worker from a Git repository, and pick
   `couchcommander`. Use these settings:
   - Name: `couchcommander-builds`
   - Production branch: `main`
   - Root directory: `pipeline`
   - Deploy command: `npx wrangler deploy`
   - Builds for other branches: off
3. After the first deploy, open the Worker's address. The first build starts
   within 10 minutes.
4. In Settings > Build, set the watch path to `pipeline/*`, so it only deploys
   again when this folder changes.
5. On GitHub, go to the repository's Settings > Webhooks > Add webhook. Put in the
   Worker's address with `/check` at the end, and leave the rest as it is.
6. Once a build is good, put the Worker's address in `os/settings.nix` as `builds`,
   such as `"https://couchcommander-builds.NAME.workers.dev"`, without a slash at the end.

## Work on it

    npm install
    npx tsc
    npx wrangler deploy --dry-run

What a build does is in `run.sh`. The version of NixOS is in `wrangler.jsonc` and has
to match `os/flake.nix`.
