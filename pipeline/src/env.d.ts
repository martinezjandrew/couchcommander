declare module "*.svg" {
  const text: string;
  export default text;
}
// Types this.ctx.exports
declare namespace Cloudflare {
  interface GlobalProps {
    mainModule: typeof import("./index");
  }
}
