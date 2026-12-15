// Complete Steam Settings data (refs 05-44, sanitized, omitting Broadcast/Voice/Music/Game Recording)

const SETTINGS_SECTIONS = [
  { id: 'account', label: 'Account', icon: 'user' },
  { id: 'friends', label: 'Friends & Chat', icon: 'users' },
  { id: 'family', label: 'Family', icon: 'users' },
  { id: 'security', label: 'Security', icon: 'shield', sepAfter: true },
  { id: 'notifications', label: 'Notifications', icon: 'bell' },
  { id: 'interface', label: 'Interface', icon: 'monitor' },
  { id: 'store', label: 'Store', icon: 'shopping-cart' },
  { id: 'library', label: 'Library', icon: 'layout-grid' },
  { id: 'downloads', label: 'Downloads', icon: 'download' },
  { id: 'storage', label: 'Storage', icon: 'hard-drive' },
  { id: 'cloud', label: 'Cloud', icon: 'cloud' },
  { id: 'ingame', label: 'In Game', icon: 'gamepad-2' },
  { id: 'compatibility', label: 'Compatibility', icon: 'cpu' },
  { id: 'accessibility', label: 'Accessibility', icon: 'accessibility', sepAfter: true },
  { id: 'controller', label: 'Controller', icon: 'gamepad-2' },
  { id: 'remoteplay', label: 'Remote Play', icon: 'cast' },
];

const SETTINGS_DATA = {
  account: {
    title: 'Account',
    groups: [
      {
        rows: [
          { type: 'button', label: 'Account Name: dasher', desc: 'dasher@example.com — Protected by Steam Guard Mobile Authenticator', btn: 'Account Details' },
          { type: 'button', label: 'Profile Name', desc: 'dasher', btn: 'Edit', action: 'openEditProfile' },
          { type: 'button', label: 'Change Password', desc: 'Update your Steam account password', btn: 'Change' },
          { type: 'button', label: 'Manage Steam Guard', desc: 'Configure two-factor authentication and authorized devices', btn: 'Manage' },
          { type: 'select', label: 'Client Beta Participation', desc: 'Opt in to vapourust preview builds', options: ['No beta chosen', 'vapourust Nightly', 'Steam Client Beta'] },
        ],
      },
    ],
  },
  friends: {
    title: 'Friends & Chat',
    groups: [
      {
        rows: [
          { type: 'toggle', label: "Append nicknames to friends' names", desc: 'Example: Friend 1 (Nickname)', on: true },
          { type: 'toggle', label: 'Group friends together by game', on: true },
          { type: 'toggle', label: 'Hide offline friends in custom categories', on: false },
          { type: 'toggle', label: 'Hide categorized friends in Online/Offline Friends', on: false },
          { type: 'toggle', label: "Ignore 'Away' status when sorting friends", on: false },
          { type: 'toggle', label: 'Sign in to friends when Steam starts', on: true },
          { type: 'toggle', label: 'Enable Animated Avatars & Animated Avatar Frames in your Friends List and Chat', on: true },
          { type: 'toggle', label: 'Compact friends list & chat view', on: false },
          { type: 'toggle', label: 'Compact favorite friends area', on: false },
        ],
      },
      {
        title: 'Chat',
        rows: [
          { type: 'toggle', label: 'Dock chats to the friends list', on: false },
          { type: 'toggle', label: 'Open a new window for new chats (rather than a tab)', on: false },
          { type: 'toggle', label: 'Remember my open chats', on: true },
          { type: 'toggle', label: 'Display timestamps in 24-hour format', on: true },
          { type: 'select', label: 'Chat font size', options: ['Small', 'Default', 'Large'] },
        ],
      },
    ],
  },
  family: {
    title: 'Family',
    groups: [
      {
        rows: [
          { type: 'button', label: 'Steam Families', desc: 'Manage family members, shared library, and parental controls', btn: 'Manage' },
          { type: 'toggle', label: 'Show Family Library games in sidebar', on: true },
        ],
      },
    ],
  },
  security: {
    title: 'Security',
    groups: [
      {
        rows: [
          { type: 'button', label: 'Steam Guard Mobile Authenticator', desc: 'Enabled — QR code sign-in supported', btn: 'Manage' },
          { type: 'button', label: 'Authorized Devices', desc: 'Deauthorize other machines signed into your account', btn: 'Manage Devices' },
          { type: 'toggle', label: "Don't save account credentials on this computer", on: false },
        ],
      },
    ],
  },
  notifications: {
    title: 'Notifications',
    groups: [
      {
        rows: [
          { type: 'toggle', label: 'Show notification toasts', desc: 'Display Wayland/desktop toast notifications', on: true },
          { type: 'toggle', label: 'Play a sound when a notification arrives', on: true },
          { type: 'toggle', label: 'When a friend joins a game', on: true },
          { type: 'toggle', label: 'When a friend comes online', on: false },
          { type: 'toggle', label: 'When I receive a direct chat message', on: true },
          { type: 'toggle', label: 'When a game download completes', on: true },
          { type: 'toggle', label: 'When an achievement is unlocked', on: true },
        ],
      },
    ],
  },
  interface: {
    title: 'Interface',
    groups: [
      {
        rows: [
          { type: 'select', label: 'Language', options: ['English', 'Português (Brasil)', 'Español'] },
          { type: 'select', label: 'Theme (vapourust)', desc: 'COSMIC / Qt6 native GPUI theme', options: ['COSMIC Dark', 'Qt6 Breeze Dark', 'Steam Classic'] },
          { type: 'select', label: 'Start Up Location', options: ['Library', 'Store', 'Friends & Chat'] },
          { type: 'toggle', label: 'Run vapourust when my computer starts', on: false },
          { type: 'toggle', label: 'Scale text and icons to match monitor settings (Wayland HiDPI)', on: true },
          { type: 'toggle', label: 'Enable GPU accelerated rendering (GPUI Vulkan/Wayland)', on: true },
          { type: 'toggle', label: 'Display web address bars when available', on: false },
        ],
      },
    ],
  },
  store: {
    title: 'Store',
    groups: [
      {
        rows: [
          { type: 'button', label: 'Mature Content', desc: 'Manage the mature content you might view on the Store and Community', btn: 'Manage' },
          { type: 'button', label: 'Exclude from My Store', desc: "Manage the types of products, tags, and specific titles you don't want to appear in your Store", btn: 'Manage' },
          { type: 'button', label: 'Discovery Queue Content', desc: 'Customize your Discovery Queue by excluding some products', btn: 'Manage' },
          { type: 'button', label: 'New On Steam Queue Content', desc: 'Customize your New On Steam Queue by excluding some products', btn: 'Manage' },
          { type: 'button', label: 'Platform Preference', desc: "Select your operating system(s) to exclude games you can't play from appearing in your Store", btn: 'Manage' },
          { type: 'button', label: 'Steam Deck Feedback', desc: 'Allow Steam to occasionally ask about your experience playing games on the Steam Deck', btn: 'Manage' },
        ],
      },
    ],
  },
  library: {
    title: 'Library',
    groups: [
      {
        rows: [
          { type: 'select', label: 'Display size for Library user interface elements', options: ['Automatic', 'Small', 'Medium', 'Large'] },
          { type: 'toggle', label: 'Low Bandwidth Mode', desc: 'Disable automatic loading of community content', on: false },
          { type: 'toggle', label: 'Low Performance Mode', desc: 'Disable certain visual transitions', on: false },
          { type: 'toggle', label: 'Disable Community Content', on: false },
          { type: 'toggle', label: 'Show game icons in the left column', on: true },
        ],
      },
    ],
  },
  downloads: {
    title: 'Downloads',
    groups: [
      {
        rows: [
          { type: 'select', label: 'Download Region', options: ['Brazil - Sao Paulo', 'Brazil - Rio de Janeiro', 'US - Miami'] },
          { type: 'toggle', label: 'Allow downloads during gameplay', on: false },
          { type: 'toggle', label: 'Throttle downloads while streaming', on: true },
          { type: 'toggle', label: 'Display download rates in bits per second', on: false },
          { type: 'toggle', label: 'Enable Shader Pre-Caching', desc: 'Download pre-compiled Vulkan shaders for faster launches', on: true },
          { type: 'button', label: 'Clear Download Cache', desc: 'Fixes issues with stuck or corrupted downloads', btn: 'Clear Cache' },
        ],
      },
    ],
  },
  storage: {
    title: 'Storage',
    custom: 'storage',
  },
  cloud: {
    title: 'Cloud',
    groups: [
      {
        rows: [
          { type: 'toggle', label: 'Enable Steam Cloud', desc: 'Synchronize saved games and settings across devices', on: true },
          { type: 'toggle', label: 'Prompt on save conflict before launching', desc: 'Let you choose between local and cloud saves when out of sync', on: true },
        ],
      },
    ],
  },
  ingame: {
    title: 'In Game',
    groups: [
      {
        rows: [
          { type: 'toggle', label: 'Enable the Steam Overlay while in-game', on: true },
          { type: 'button', label: 'Overlay shortcut keys', desc: 'Shift + Tab', btn: 'Change' },
          { type: 'select', label: 'In-game FPS counter', options: ['Off', 'Top-left', 'Top-right', 'Bottom-right', 'Bottom-left'] },
          { type: 'toggle', label: 'In-game FPS counter high contrast color', on: false },
          { type: 'button', label: 'Screenshot shortcut keys', desc: 'F12', btn: 'Change' },
          { type: 'toggle', label: 'Display a notification when a screenshot is taken', on: true },
          { type: 'toggle', label: 'Open screenshot uploader after closing a game', on: true },
        ],
      },
    ],
  },
  compatibility: {
    title: 'Compatibility',
    groups: [
      {
        title: 'Steam Play',
        rows: [
          { type: 'select', label: 'Default compatibility tool:', options: ['proton-cachyos-11.0-20261015-slr', 'Proton Experimental', 'Proton 9.0-4', 'GE-Proton10-1'] },
          { type: 'toggle', label: 'Show all compatibility tools', on: true },
        ],
      },
    ],
  },
  accessibility: {
    title: 'Accessibility',
    groups: [
      {
        rows: [
          { type: 'toggle', label: 'High Contrast Mode', on: false },
          { type: 'toggle', label: 'Reduce Motion', desc: 'Disable non-essential animations', on: false },
          { type: 'select', label: 'UI Scale', options: ['100%', '115%', '125%', '150%'] },
        ],
      },
    ],
  },
  controller: {
    title: 'Controller',
    groups: [
      {
        rows: [
          { type: 'button', label: 'Detected Controllers', desc: 'DualSense Wireless Controller (USB)', btn: 'Test Device Inputs' },
          { type: 'toggle', label: 'Enable Steam Input for Xbox controllers', on: true },
          { type: 'select', label: 'PlayStation Controller Support', options: ['Enabled in Games w/o Support', 'Enabled', 'Not Enabled'] },
          { type: 'toggle', label: 'Enable Steam Input for generic controllers', on: false },
        ],
      },
    ],
  },
  remoteplay: {
    title: 'Remote Play',
    groups: [
      {
        rows: [
          { type: 'toggle', label: 'Enable Remote Play', desc: 'Stream games from this PC to other devices (reuses Steam runtime)', on: true },
          { type: 'select', label: 'Video quality', options: ['Balanced', 'Fast', 'Beautiful'] },
          { type: 'toggle', label: 'Enable hardware encoding (VAAPI / NVENC)', on: true },
        ],
      },
    ],
  },
};

const STORAGE_GAMES = [
  { name: 'Cyberpunk 2077', size: '78.4 GB', lastPlayed: 'Yesterday' },
  { name: 'Alan Wake', size: '11.2 GB', lastPlayed: 'Today' },
  { name: 'Deep Rock Galactic', size: '3.6 GB', lastPlayed: 'Yesterday' },
  { name: 'Phasmophobia', size: '24.8 GB', lastPlayed: '3 days ago' },
  { name: 'Risk of Rain 2', size: '4.1 GB', lastPlayed: 'Last week' },
  { name: 'Picayune Dreams', size: '1.2 GB', lastPlayed: 'Today' },
];
