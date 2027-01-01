/* TV skins: what each service needs to feel at home on a TV.

   Everything here is optional, and nothing breaks when a site changes: a line
   that no longer matches is skipped, and the plain d-pad still works. Buttons
   like "Skip intro" are also found by what they say, so those lines are only
   for sites where that isn't enough.

     hosts   which websites this is for, subdomains included
     path    only pages whose address matches this
     width   how wide the site should think the TV is. Smaller is bigger text.
             1280 if left out
     hide    things with no use on a TV
     start   what to highlight first, best one first
     quick   buttons for the phone, by the name they get there
     css     anything else
     title   where the player shows the title, then the episode
     episode the episode, if that is somewhere else
     keep    the parts after the ? that say which video it is. The rest is dropped
     hash    true if the part after the # says which video it is
     time    the part after the ? that says where to start
     single  videos here aren't episodes of something
     music   nothing here is for Continue watching

   To add a service: copy one, change it, open the site, done. */
const PLAY = 'a[aria-label^="Play" i],button[aria-label^="Play" i],a[aria-label^="Resume" i],button[aria-label^="Resume" i],a[aria-label^="Watch" i],button[aria-label^="Watch" i]';
const SKINS = [
  {
    name: 'Netflix', hosts: ['netflix.com'],
    title: ['[data-uia="video-title"]'],
    hide: ['.member-footer', '.footer-wrapper', '[data-uia="footer"]'],
    start: ['.profile-link', '[data-uia="play-button"]', '.billboard-links a', '.slider-item a'],
    quick: {
      'Skip intro': ['[data-uia="player-skip-intro"]'],
      'Skip recap': ['[data-uia="player-skip-recap"]', '[data-uia="player-skip-preplay"]'],
      'Next episode': ['[data-uia="next-episode-seamless-button"]', '[data-uia="next-episode-seamless-button-draining"]'],
      'Keep watching': ['[data-uia="interrupt-autoplay-continue"]'],
    },
  },
  {
    name: 'YouTube TV', hosts: ['tv.youtube.com'],
    title: ['.ytp-title-text'],
    start: [PLAY, 'ytu-endpoint a', 'a[href^="watch"]'],
    quick: { 'Skip ad': ['.ytp-ad-skip-button-modern', '.ytp-skip-ad-button', '.ytp-ad-skip-button'] },
  },
  {
    name: 'YouTube Music', hosts: ['music.youtube.com'], width: 1100, music: true,
    start: ['ytmusic-two-row-item-renderer a', 'ytmusic-responsive-list-item-renderer a'],
    quick: {
      Previous: ['ytmusic-player-bar .previous-button', 'ytmusic-player-bar [aria-label="Previous"]'],
      'Next song': ['ytmusic-player-bar .next-button', 'ytmusic-player-bar [aria-label="Next"]'],
    },
  },
  {
    name: 'YouTube', hosts: ['youtube.com'], width: 1200, keep: ['v'], time: 't', single: true,
    hide: ['ytd-guide-renderer #footer', 'ytd-mini-guide-renderer', 'ytd-merch-shelf-renderer', '#comments', 'tp-yt-paper-toast'],
    css: 'ytd-app{--ytd-mini-guide-width:0px!important}ytd-page-manager{margin-left:0!important}',
    start: ['ytd-rich-item-renderer a#thumbnail', 'ytd-rich-item-renderer a[href^="/watch"]', 'ytd-video-renderer a#thumbnail'],
    quick: {
      'Skip ad': ['.ytp-skip-ad-button', '.ytp-ad-skip-button-modern', '.ytp-ad-skip-button'],
      'Next video': ['.ytp-autonav-endscreen-upnext-play-button', '.ytp-fullscreen .ytp-next-button'],
    },
  },
  {
    name: 'Disney+', hosts: ['disneyplus.com'], shadow: true,
    title: ['.title-field', '[data-testid="player-title"]'], episode: ['.subtitle-field'],
    hide: ['footer', '#app_footer'],
    start: ['[data-testid="profile-avatar"]', '[data-testid*="play" i]', PLAY, 'a[data-testid="set-item"]'],
    quick: { 'Skip intro': ['.skip__button', 'button.skip-button'] },
  },
  {
    name: 'Hulu', hosts: ['hulu.com'],
    title: ['.PlayerMetadata__titleText', '[data-testid="player-metadata-title"]'], episode: ['.PlayerMetadata__subTitle'],
    hide: ['footer', '.Footer', '.GlobalFooter'],
    start: ['[data-testid*="profile" i]', '[data-testid*="play" i]', PLAY],
    quick: { 'Skip intro': ['.SkipButton__button', '[data-testid="skip-button"]'], 'Next episode': ['.EndCardButton', '[data-testid="up-next-button"]'] },
  },
  {
    name: 'HBO Max', hosts: ['hbomax.com', 'max.com'], shadow: true,
    title: ['[data-testid="player-ux-asset-title"]'], episode: ['[data-testid="player-ux-asset-subtitle"]', '[data-testid="player-ux-season-episode"]'],
    hide: ['footer', '[data-testid="footer"]'],
    start: ['[data-testid*="profile" i] button', '[data-testid*="hero" i] a', PLAY, '[data-testid*="tile" i] a'],
    quick: { 'Skip intro': ['[data-testid="player-ux-skip-button"]'], 'Next episode': ['[data-testid="player-ux-up-next-button"]'] },
  },
  {
    name: 'Prime Video', hosts: ['amazon.com', 'primevideo.com'], path: /^\/(gp\/video|video|detail|region|storefront|$)/,
    title: ['.atvwebplayersdk-title-text'], episode: ['.atvwebplayersdk-subtitle-text'],
    hide: ['#navFooter', '#rhf', '#nav-main', '#nav-subnav', 'footer', '[data-testid="footer"]'],
    start: ['[data-testid*="profile" i] a', '[data-testid="play-button"]', '[data-testid*="play" i]', PLAY],
    quick: {
      'Skip intro': ['.atvwebplayersdk-skipelement-button'],
      'Next episode': ['.atvwebplayersdk-nextupcard-button'],
    },
  },
  {
    name: 'Apple TV', hosts: ['tv.apple.com'], shadow: true,
    hide: ['footer', 'amp-footer'],
    start: ['[data-testid="button-base"]', PLAY, '[data-testid="lockup"] a', '.shelf-grid a'],
  },
  {
    name: 'Paramount+', hosts: ['paramountplus.com'],
    hide: ['footer', '.footer', '#global-footer'],
    start: ['.profile a', '.hero a.button', '.hero-carousel a', PLAY],
    quick: { 'Skip intro': ['.skip-button', '[class*="skip-intro" i]'] },
  },
  {
    name: 'Peacock', hosts: ['peacocktv.com'],
    hide: ['footer', '[data-testid="footer"]'],
    start: ['[data-testid*="persona" i]', '[data-testid*="profile" i]', '[data-testid*="play" i]', PLAY],
    quick: { 'Skip intro': ['[data-testid="skip-button"]', '.playback-skip-button'], 'Next episode': ['[data-testid="playback-binge-button"]'] },
  },
  {
    name: 'Twitch', hosts: ['twitch.tv'], width: 1200, single: true,
    hide: ['.side-nav', '[data-a-target="side-nav-bar"]', '[data-a-target="right-column-chat-bar"]', '.right-column', '.consent-banner'],
    start: ['[data-a-target="preview-card-image-link"]', '[data-a-target="home-live-overlay-button"]', 'article a'],
    quick: { 'Start watching': ['[data-a-target="content-classification-gate-overlay-start-watching-button"]', '[data-a-target="player-overlay-mature-accept"]'] },
  },
  {
    name: 'Crunchyroll', hosts: ['crunchyroll.com'],
    hide: ['footer', '[class*="app-footer" i]', '[class*="comments" i]'],
    start: ['[class*="profile-item" i]', '[data-t="continue-watching-btn"]', '[data-t*="watching-btn"]', PLAY, '[data-t="episode-card"] a'],
    quick: { 'Skip intro': ['[data-testid="skipButton"]', '[data-testid="skipIntroText"]'], 'Next episode': ['[data-t="next-episode"] a'] },
  },
  {
    name: 'Tubi', hosts: ['tubitv.com'],
    hide: ['footer', '[class*="footer" i]'],
    start: ['a[href*="/movies/"]', 'a[href*="/tv-shows/"]', 'a[href*="/series/"]', PLAY],
    quick: { 'Next episode': ['[data-test-id*="autoplay" i] button'] },
  },
  {
    name: 'Pluto TV', hosts: ['pluto.tv'],
    hide: ['footer'],
    start: ['[class*="channelListItem" i]', '[data-testid*="channel" i]', PLAY, 'a[href*="/live-tv/"]'],
  },
  {
    name: 'Plex', hosts: ['plex.tv'], hash: true,
    hide: ['[class*="PromoBanner" i]'],
    start: ['[data-testid="preplay-play"]', '[data-testid="cellItem"] a', '[class*="MetadataPosterCard"] a', PLAY],
    quick: { 'Skip intro': ['[class*="AudioVideoFullPlayer-overlayButton"]', 'button[class*="overlayButton" i]'] },
  },
  {
    name: 'Spotify', hosts: ['spotify.com'], width: 1100, music: true,
    hide: ['footer', '[data-testid="download-button"]', 'a[href="/download"]'],
    start: ['[data-testid="card-click-handler"]', '[data-testid="play-button"]', '[data-testid*="shortcut" i] a'],
    quick: { Previous: ['[data-testid="control-button-skip-back"]'], 'Next song': ['[data-testid="control-button-skip-forward"]'] },
  },
];

const skinFor = (host, path = '/') => SKINS.find((s) =>
  s.hosts.some((h) => host === h || host.endsWith('.' + h)) && (!s.path || s.path.test(path)));

/* What the buttons say, on any site at all. The first group only counts while
   a video is on. */
const QUICK_WORDS = [
  ['Skip intro', /^skip (the )?(intro|opening|opening credits|titles|song)$/i],
  ['Skip recap', /^skip (the )?(recap|previously)$/i],
  ['Skip credits', /^skip (the )?(credits|ending|outro)$/i],
  ['Skip ad', /^skip( the)? ads?$/i],
  ['Skip', /^skip$/i],
  ['Next episode', /^(play |watch )?(the )?next episode\b/i],
  ['Keep watching', /^((yes, )?(continue|keep) (watching|playing)|(i'm|im|yes, i'm) still (watching|here)|continue without interruption|resume watching)$/i],
];
const WHO = /^(who.{0,2}s watching|choose (a |your )?profile|select (a |your )?profile|who.{0,2}s (there|this))\W*$/i;
const NOT_A_PROFILE = /^(add|new|edit|manage|done|create|kids? settings|sign out|log ?out|learn|help|close|back|menu|.{0,3}profiles?$)/i;
