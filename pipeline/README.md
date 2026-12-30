# Build pipeline

Every merge to `main` is tested and built in a Cloudflare Container. The result
goes to R2, and the mini PC downloads it from there.

    merge to main --> GitHub calls /check --> Worker --> container runs build.sh
                                                              |
    mini PC  <-- couch-update <-- Worker  <------------------ R2

- One build runs at a time. Merges that land during a build go into the next one.
- A failed build changes nothing: the newest good one stays on offer.
- Every 10 minutes it also looks for itself, in case GitHub's call got lost.
- `/check` needs no password. All it can do is build the newest commit on `main`,
  and each commit builds once.
- It holds no keys. The downloads are public, like the code.

## Set it up, once

Containers need the Workers Paid plan. Nothing to install: Cloudflare builds and
deploys this folder by itself.

1. In the Cloudflare dashboard, open R2 and turn it on.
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
   Worker's address with `/check` at the end, and leave the rest as it is. Now
   builds start right after a merge.

## Work on it

    npm install
    npx tsc
    npx wrangler deploy --dry-run

What a build does is in `../build.sh`, so changing that needs no deploy here.
`run.sh` and the `Dockerfile` are the container around it. The Rust version is the
newest one from when the container image was last built.
