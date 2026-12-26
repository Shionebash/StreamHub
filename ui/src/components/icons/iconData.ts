// Broadcast Deck Flat Icon Theme
// Strictly flat geometric 24x24 vector primitives with theme-adaptive fills.
// Zero gradients, zero filters, zero specular reflections, consistent rx=2.5..3 geometry.

export type IconTone = 'base' | 'muted' | 'accent' | 'live' | 'gold' | 'mint' | 'solid';

export type IconPrimitive =
  | {
      tag: 'path';
      d: string;
      fill?: IconTone;
      stroke?: boolean;
      strokeWidth?: number;
      primaryFill?: boolean;
    }
  | {
      tag: 'rect';
      x: number;
      y: number;
      width: number;
      height: number;
      rx?: number;
      ry?: number;
      fill?: IconTone;
      stroke?: boolean;
      strokeWidth?: number;
      primaryFill?: boolean;
    }
  | {
      tag: 'circle';
      cx: number;
      cy: number;
      r: number;
      fill?: IconTone;
      stroke?: boolean;
      strokeWidth?: number;
      primaryFill?: boolean;
    }
  | {
      tag: 'polygon';
      points: string;
      fill?: IconTone;
      stroke?: boolean;
      strokeWidth?: number;
      primaryFill?: boolean;
    }
  | {
      tag: 'polyline';
      points: string;
      fill?: IconTone;
      stroke?: boolean;
      strokeWidth?: number;
      primaryFill?: boolean;
    }
  | {
      tag: 'line';
      x1: number;
      y1: number;
      x2: number;
      y2: number;
      fill?: IconTone;
      stroke?: boolean;
      strokeWidth?: number;
      primaryFill?: boolean;
    };

export const ICON_DATA = {
  // --- Brand mark -----------------------------------------------------------
  StreamHub: [
    { tag: 'rect', x: 3, y: 4, width: 18, height: 14, rx: 3, fill: 'accent', primaryFill: true },
    { tag: 'polyline', points: '7,12 9.5,12 11,9 13,14 14.5,11 17,11' },
    { tag: 'line', x1: 8.5, y1: 20, x2: 15.5, y2: 20 },
    { tag: 'circle', cx: 17.5, cy: 7.5, r: 1.5, fill: 'solid', stroke: false },
  ],

  // --- Media & Broadcast ----------------------------------------------------
  Tv: [
    { tag: 'rect', x: 3, y: 7, width: 18, height: 13, rx: 2.5, fill: 'accent', primaryFill: true },
    { tag: 'polyline', points: '8,3 12,7 16,3' },
  ],
  MonitorPlay: [
    { tag: 'rect', x: 3, y: 4, width: 18, height: 13, rx: 2.5, fill: 'accent', primaryFill: true },
    { tag: 'polygon', points: '10.5,8 15,10.5 10.5,13', fill: 'solid', stroke: false },
    { tag: 'line', x1: 12, y1: 17, x2: 12, y2: 20 },
    { tag: 'line', x1: 8.5, y1: 20, x2: 15.5, y2: 20 },
  ],
  Radio: [
    { tag: 'circle', cx: 12, cy: 12, r: 2.2, fill: 'live', primaryFill: true },
    { tag: 'path', d: 'M8.5 15.5a5 5 0 0 1 0-7' },
    { tag: 'path', d: 'M15.5 8.5a5 5 0 0 1 0 7' },
    { tag: 'path', d: 'M5.5 18.5a9.2 9.2 0 0 1 0-13' },
    { tag: 'path', d: 'M18.5 5.5a9.2 9.2 0 0 1 0 13' },
  ],
  Video: [
    { tag: 'rect', x: 3, y: 6.5, width: 12.5, height: 11, rx: 2.5, fill: 'accent', primaryFill: true },
    { tag: 'polygon', points: '15.5,10.2 21,7.5 21,16.5 15.5,13.8', fill: 'accent' },
  ],
  Headphones: [
    { tag: 'path', d: 'M4 14v-2a8 8 0 0 1 16 0v2' },
    { tag: 'rect', x: 3.5, y: 13, width: 4.5, height: 7, rx: 2, fill: 'accent', primaryFill: true },
    { tag: 'rect', x: 16, y: 13, width: 4.5, height: 7, rx: 2, fill: 'accent' },
  ],
  Play: [
    { tag: 'polygon', points: '7,4.5 19.5,12 7,19.5', fill: 'accent', primaryFill: true },
  ],
  Pause: [
    { tag: 'rect', x: 5.5, y: 4.5, width: 4.5, height: 15, rx: 1.5, fill: 'accent', primaryFill: true },
    { tag: 'rect', x: 14, y: 4.5, width: 4.5, height: 15, rx: 1.5, fill: 'accent' },
  ],
  Square: [
    { tag: 'rect', x: 5.5, y: 5.5, width: 13, height: 13, rx: 2.5, fill: 'muted', primaryFill: true },
  ],
  Volume2: [
    { tag: 'polygon', points: '4,9 8.5,9 13.5,5 13.5,19 8.5,15 4,15', fill: 'accent', primaryFill: true },
    { tag: 'path', d: 'M16.5 9.2a4.2 4.2 0 0 1 0 5.6' },
    { tag: 'path', d: 'M19 6.5a8 8 0 0 1 0 11' },
  ],
  VolumeX: [
    { tag: 'polygon', points: '4,9 8.5,9 13.5,5 13.5,19 8.5,15 4,15', fill: 'muted', primaryFill: true },
    { tag: 'line', x1: 16.5, y1: 9.5, x2: 21, y2: 14.5 },
    { tag: 'line', x1: 21, y1: 9.5, x2: 16.5, y2: 14.5 },
  ],
  Maximize2: [
    { tag: 'polyline', points: '14.5,4.5 19.5,4.5 19.5,9.5' },
    { tag: 'polyline', points: '9.5,19.5 4.5,19.5 4.5,14.5' },
    { tag: 'line', x1: 19.5, y1: 4.5, x2: 14, y2: 10 },
    { tag: 'line', x1: 4.5, y1: 19.5, x2: 10, y2: 14 },
  ],
  Minimize2: [
    { tag: 'polyline', points: '4.5,14.5 9.5,14.5 9.5,19.5' },
    { tag: 'polyline', points: '19.5,9.5 14.5,9.5 14.5,4.5' },
    { tag: 'line', x1: 14.5, y1: 9.5, x2: 20, y2: 4 },
    { tag: 'line', x1: 4, y1: 20, x2: 9.5, y2: 14.5 },
  ],

  // --- Navigation & Layout --------------------------------------------------
  List: [
    { tag: 'rect', x: 3.5, y: 4.5, width: 17, height: 15, rx: 2.5, fill: 'base', primaryFill: true },
    { tag: 'line', x1: 7.5, y1: 9, x2: 16.5, y2: 9 },
    { tag: 'line', x1: 7.5, y1: 12, x2: 16.5, y2: 12 },
    { tag: 'line', x1: 7.5, y1: 15, x2: 13.5, y2: 15 },
  ],
  LayoutGrid: [
    { tag: 'rect', x: 3.5, y: 3.5, width: 7, height: 7, rx: 2, fill: 'base', primaryFill: true },
    { tag: 'rect', x: 13.5, y: 3.5, width: 7, height: 7, rx: 2, fill: 'muted' },
    { tag: 'rect', x: 3.5, y: 13.5, width: 7, height: 7, rx: 2, fill: 'muted' },
    { tag: 'rect', x: 13.5, y: 13.5, width: 7, height: 7, rx: 2, fill: 'base' },
  ],
  Heart: [
    {
      tag: 'path',
      d: 'M12 20s-7.5-4.6-7.5-10.2A4.3 4.3 0 0 1 8.8 5.5c1.3 0 2.5.6 3.2 1.7.7-1.1 1.9-1.7 3.2-1.7a4.3 4.3 0 0 1 4.3 4.3C19.5 15.4 12 20 12 20Z',
      fill: 'muted',
      primaryFill: true,
    },
  ],
  Users: [
    { tag: 'circle', cx: 9.5, cy: 8.5, r: 3.2, fill: 'base', primaryFill: true },
    { tag: 'path', d: 'M3.5 19.5a6 6 0 0 1 12 0', fill: 'base' },
    { tag: 'circle', cx: 16.8, cy: 9.3, r: 2.3, fill: 'muted' },
    { tag: 'path', d: 'M15.8 14.2a4.7 4.7 0 0 1 4.7 4.7' },
  ],
  User: [
    { tag: 'circle', cx: 12, cy: 8.5, r: 3.8, fill: 'base', primaryFill: true },
    { tag: 'path', d: 'M5 20a7 7 0 0 1 14 0', fill: 'base' },
  ],
  Compass: [
    { tag: 'circle', cx: 12, cy: 12, r: 8.5, fill: 'accent', primaryFill: true },
    { tag: 'polygon', points: '15.8,8.2 13.8,13.8 8.2,15.8 10.2,10.2', fill: 'solid', stroke: false },
  ],
  Settings: [
    {
      tag: 'path',
      d: 'M12 3.5l1.6 1.9 2.4-.5.9 2.3 2.3 1-.3 2.4 1.6 1.9-1.6 1.9.3 2.4-2.3 1-.9 2.3-2.4-.5L12 20.5l-1.6-1.9-2.4.5-.9-2.3-2.3-1 .3-2.4L3.5 12l1.6-1.9-.3-2.4 2.3-1 .9-2.3 2.4.5L12 3.5Z',
      fill: 'muted',
      primaryFill: true,
    },
    { tag: 'circle', cx: 12, cy: 12, r: 3, fill: 'base' },
  ],
  Settings2: [
    { tag: 'line', x1: 4, y1: 8, x2: 20, y2: 8 },
    { tag: 'line', x1: 4, y1: 16, x2: 20, y2: 16 },
    { tag: 'circle', cx: 9, cy: 8, r: 2.8, fill: 'base', primaryFill: true },
    { tag: 'circle', cx: 15, cy: 16, r: 2.8, fill: 'base' },
  ],
  PanelLeftClose: [
    { tag: 'rect', x: 3.5, y: 4.5, width: 17, height: 15, rx: 2.5, fill: 'muted', primaryFill: true },
    { tag: 'line', x1: 9.5, y1: 4.5, x2: 9.5, y2: 19.5 },
    { tag: 'polyline', points: '15.5,9.5 13,12 15.5,14.5' },
  ],
  PanelLeftOpen: [
    { tag: 'rect', x: 3.5, y: 4.5, width: 17, height: 15, rx: 2.5, fill: 'muted', primaryFill: true },
    { tag: 'line', x1: 9.5, y1: 4.5, x2: 9.5, y2: 19.5 },
    { tag: 'polyline', points: '13.5,9.5 16,12 13.5,14.5' },
  ],
  PanelRightClose: [
    { tag: 'rect', x: 3.5, y: 4.5, width: 17, height: 15, rx: 2.5, fill: 'muted', primaryFill: true },
    { tag: 'line', x1: 14.5, y1: 4.5, x2: 14.5, y2: 19.5 },
    { tag: 'polyline', points: '8.5,9.5 11,12 8.5,14.5' },
  ],

  // --- Chat & Status --------------------------------------------------------
  MessageSquare: [
    {
      tag: 'path',
      d: 'M4 6.5A2.5 2.5 0 0 1 6.5 4h11A2.5 2.5 0 0 1 20 6.5v8a2.5 2.5 0 0 1-2.5 2.5H9.5L4.5 20.5V17A2.5 2.5 0 0 1 4 15.5v-9Z',
      fill: 'accent',
      primaryFill: true,
    },
    { tag: 'line', x1: 8, y1: 9.5, x2: 16, y2: 9.5 },
    { tag: 'line', x1: 8, y1: 12.8, x2: 13.5, y2: 12.8 },
  ],
  SendHorizontal: [
    { tag: 'polygon', points: '4,5 20.5,12 4,19 7,12', fill: 'accent', primaryFill: true },
    { tag: 'line', x1: 7, y1: 12, x2: 13, y2: 12 },
  ],
  Smile: [
    { tag: 'circle', cx: 12, cy: 12, r: 8.5, fill: 'muted', primaryFill: true },
    { tag: 'circle', cx: 9.2, cy: 10.2, r: 1, fill: 'solid', stroke: false },
    { tag: 'circle', cx: 14.8, cy: 10.2, r: 1, fill: 'solid', stroke: false },
    { tag: 'path', d: 'M8.5 14.3a4.2 4.2 0 0 0 7 0' },
  ],
  Reply: [
    { tag: 'polyline', points: '9,16.5 4.5,12 9,7.5' },
    { tag: 'path', d: 'M4.5 12H14a5.5 5.5 0 0 1 5.5 5.5V19' },
  ],
  Hash: [
    { tag: 'line', x1: 4.5, y1: 9.5, x2: 19.5, y2: 9.5 },
    { tag: 'line', x1: 4.5, y1: 14.5, x2: 19.5, y2: 14.5 },
    { tag: 'line', x1: 10, y1: 4.5, x2: 8.5, y2: 19.5 },
    { tag: 'line', x1: 15.5, y1: 4.5, x2: 14, y2: 19.5 },
  ],
  Lock: [
    { tag: 'path', d: 'M8 10.5V8a4 4 0 0 1 8 0v2.5' },
    { tag: 'rect', x: 5, y: 10.5, width: 14, height: 9.5, rx: 2.5, fill: 'muted', primaryFill: true },
    { tag: 'circle', cx: 12, cy: 15.2, r: 1.3, fill: 'solid', stroke: false },
  ],
  ShieldAlert: [
    {
      tag: 'path',
      d: 'M12 3.5l7 2.8v5.6c0 4.2-2.9 7.6-7 8.8-4.1-1.2-7-4.6-7-8.8V6.3l7-2.8Z',
      fill: 'live',
      primaryFill: true,
    },
    { tag: 'line', x1: 12, y1: 8.5, x2: 12, y2: 12.8 },
    { tag: 'circle', cx: 12, cy: 15.8, r: 0.9, fill: 'solid', stroke: false },
  ],
  Info: [
    { tag: 'circle', cx: 12, cy: 12, r: 8.5, fill: 'accent', primaryFill: true },
    { tag: 'line', x1: 12, y1: 11, x2: 12, y2: 16 },
    { tag: 'circle', cx: 12, cy: 8, r: 0.9, fill: 'solid', stroke: false },
  ],
  CircleAlert: [
    { tag: 'circle', cx: 12, cy: 12, r: 8.5, fill: 'live', primaryFill: true },
    { tag: 'line', x1: 12, y1: 8, x2: 12, y2: 12.8 },
    { tag: 'circle', cx: 12, cy: 15.9, r: 0.9, fill: 'solid', stroke: false },
  ],
  CheckCircle2: [
    { tag: 'circle', cx: 12, cy: 12, r: 8.5, fill: 'mint', primaryFill: true },
    { tag: 'polyline', points: '8.5,12.2 11,14.8 15.8,9.5' },
  ],
  KeyRound: [
    { tag: 'circle', cx: 8.5, cy: 12, r: 4, fill: 'gold', primaryFill: true },
    { tag: 'line', x1: 12.5, y1: 12, x2: 20, y2: 12 },
    { tag: 'line', x1: 17.5, y1: 12, x2: 17.5, y2: 15 },
    { tag: 'line', x1: 20, y1: 12, x2: 20, y2: 14.5 },
  ],

  // --- Points, Mining & Favorites -------------------------------------------
  Gem: [
    { tag: 'polygon', points: '7,4.5 17,4.5 20.5,9.5 12,19.5 3.5,9.5', fill: 'gold', primaryFill: true },
    { tag: 'line', x1: 3.5, y1: 9.5, x2: 20.5, y2: 9.5 },
    { tag: 'polyline', points: '8.8,9.5 12,19.5 15.2,9.5' },
  ],
  Gift: [
    { tag: 'rect', x: 4.5, y: 11.5, width: 15, height: 8.5, rx: 2, fill: 'gold', primaryFill: true },
    { tag: 'rect', x: 3.5, y: 8, width: 17, height: 3.5, rx: 1.5, fill: 'gold' },
    { tag: 'line', x1: 12, y1: 8, x2: 12, y2: 20 },
    { tag: 'path', d: 'M12 8C10.5 4.8 7 4.6 7 6.8c0 1.2 1.8 1.2 5 1.2Z' },
    { tag: 'path', d: 'M12 8c1.5-3.2 5-3.4 5-1.2 0 1.2-1.8 1.2-5 1.2Z' },
  ],
  Zap: [
    { tag: 'polygon', points: '13.5,3.5 5.5,13 11.5,13 10.5,20.5 18.5,11 12.5,11', fill: 'mint', primaryFill: true },
  ],
  Pickaxe: [
    { tag: 'path', d: 'M5 7.5a11 11 0 0 1 11.5 11.5', fill: 'mint', primaryFill: true },
    { tag: 'path', d: 'M8 5a14 14 0 0 1 11 11' },
    { tag: 'line', x1: 14.5, y1: 9.5, x2: 5, y2: 19 },
  ],
  Sparkles: [
    {
      tag: 'polygon',
      points: '11.5,4 13.4,8.6 18,10.5 13.4,12.4 11.5,17 9.6,12.4 5,10.5 9.6,8.6',
      fill: 'gold',
      primaryFill: true,
    },
    {
      tag: 'polygon',
      points: '18,15.5 18.8,17.2 20.5,18 18.8,18.8 18,20.5 17.2,18.8 15.5,18 17.2,17.2',
      fill: 'gold',
      stroke: false,
    },
  ],
  Star: [
    {
      tag: 'polygon',
      points: '12,4 14.5,9.1 20.1,9.9 16,13.9 17,19.5 12,16.8 7,19.5 8,13.9 3.9,9.9 9.5,9.1',
      fill: 'gold',
      primaryFill: true,
    },
  ],

  // --- Theme & Utility ------------------------------------------------------
  Sun: [
    { tag: 'circle', cx: 12, cy: 12, r: 4.5, fill: 'gold', primaryFill: true },
    { tag: 'line', x1: 12, y1: 3.5, x2: 12, y2: 5.5 },
    { tag: 'line', x1: 12, y1: 18.5, x2: 12, y2: 20.5 },
    { tag: 'line', x1: 3.5, y1: 12, x2: 5.5, y2: 12 },
    { tag: 'line', x1: 18.5, y1: 12, x2: 20.5, y2: 12 },
    { tag: 'line', x1: 6, y1: 6, x2: 7.4, y2: 7.4 },
    { tag: 'line', x1: 16.6, y1: 16.6, x2: 18, y2: 18 },
    { tag: 'line', x1: 18, y1: 6, x2: 16.6, y2: 7.4 },
    { tag: 'line', x1: 7.4, y1: 16.6, x2: 6, y2: 18 },
  ],
  Moon: [
    {
      tag: 'path',
      d: 'M18.8 14.8A7.5 7.5 0 0 1 9.2 5.2a7.5 7.5 0 1 0 9.6 9.6Z',
      fill: 'muted',
      primaryFill: true,
    },
  ],
  Search: [
    { tag: 'circle', cx: 10.8, cy: 10.8, r: 6.2, fill: 'muted', primaryFill: true },
    { tag: 'line', x1: 15.4, y1: 15.4, x2: 19.8, y2: 19.8 },
  ],
  Plus: [
    { tag: 'line', x1: 12, y1: 5.5, x2: 12, y2: 18.5 },
    { tag: 'line', x1: 5.5, y1: 12, x2: 18.5, y2: 12 },
  ],
  Minus: [
    { tag: 'line', x1: 5.5, y1: 12, x2: 18.5, y2: 12 },
  ],
  X: [
    { tag: 'line', x1: 6.5, y1: 6.5, x2: 17.5, y2: 17.5 },
    { tag: 'line', x1: 17.5, y1: 6.5, x2: 6.5, y2: 17.5 },
  ],
  Check: [
    { tag: 'polyline', points: '5,12.5 9.8,17.2 19,7' },
  ],
  ArrowDown: [
    { tag: 'line', x1: 12, y1: 5, x2: 12, y2: 18.5 },
    { tag: 'polyline', points: '6.5,13.5 12,19 17.5,13.5' },
  ],
  ArrowLeft: [
    { tag: 'line', x1: 19, y1: 12, x2: 5.5, y2: 12 },
    { tag: 'polyline', points: '10.5,6.5 5,12 10.5,17.5' },
  ],
  ArrowUpCircle: [
    { tag: 'circle', cx: 12, cy: 12, r: 8.5, fill: 'accent', primaryFill: true },
    { tag: 'polyline', points: '8.5,11.5 12,8 15.5,11.5' },
    { tag: 'line', x1: 12, y1: 8.2, x2: 12, y2: 16 },
  ],
  ChevronDown: [
    { tag: 'polyline', points: '6.5,9.5 12,15 17.5,9.5' },
  ],
  ChevronLeft: [
    { tag: 'polyline', points: '14.5,6.5 9,12 14.5,17.5' },
  ],
  ChevronRight: [
    { tag: 'polyline', points: '9.5,6.5 15,12 9.5,17.5' },
  ],
  CornerDownLeft: [
    { tag: 'polyline', points: '9,10.5 4.5,15 9,19.5' },
    { tag: 'path', d: 'M19.5 5.5v6a3.5 3.5 0 0 1-3.5 3.5H4.5' },
  ],
  Copy: [
    { tag: 'rect', x: 8.5, y: 8.5, width: 11.5, height: 11.5, rx: 2.5, fill: 'base', primaryFill: true },
    { tag: 'path', d: 'M6 15.5h-.5A2 2 0 0 1 3.5 13.5v-8A2 2 0 0 1 5.5 3.5h8a2 2 0 0 1 2 2V6' },
  ],
  Trash2: [
    { tag: 'path', d: 'M6.5 7.5h11l-.9 11a2 2 0 0 1-2 1.8H9.4a2 2 0 0 1-2-1.8l-.9-11Z', fill: 'muted', primaryFill: true },
    { tag: 'line', x1: 4.5, y1: 7.5, x2: 19.5, y2: 7.5 },
    { tag: 'path', d: 'M9 7.5V5.3A1.3 1.3 0 0 1 10.3 4h3.4A1.3 1.3 0 0 1 15 5.3v2.2' },
    { tag: 'line', x1: 10.2, y1: 11.2, x2: 10.2, y2: 16 },
    { tag: 'line', x1: 13.8, y1: 11.2, x2: 13.8, y2: 16 },
  ],
  RefreshCw: [
    { tag: 'path', d: 'M19.5 12a7.5 7.5 0 1 1-2.2-5.3' },
    { tag: 'polyline', points: '17.5,3.8 17.5,7.2 14,7.2' },
  ],
  RotateCcw: [
    { tag: 'path', d: 'M4.5 12a7.5 7.5 0 1 0 2.2-5.3' },
    { tag: 'polyline', points: '6.5,3.8 6.5,7.2 10,7.2' },
  ],
  Download: [
    { tag: 'rect', x: 4, y: 14, width: 16, height: 6, rx: 2, fill: 'accent', primaryFill: true },
    { tag: 'line', x1: 12, y1: 4, x2: 12, y2: 12.5 },
    { tag: 'polyline', points: '8.5,9.5 12,13 15.5,9.5' },
  ],
  ExternalLink: [
    { tag: 'path', d: 'M14 4.5h5.5V10' },
    { tag: 'line', x1: 10.5, y1: 13.5, x2: 19.5, y2: 4.5 },
    {
      tag: 'path',
      d: 'M18 13.5v4a2 2 0 0 1-2 2H6.5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4',
      fill: 'muted',
      primaryFill: true,
    },
  ],
  Eye: [
    {
      tag: 'path',
      d: 'M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6Z',
      fill: 'muted',
      primaryFill: true,
    },
    { tag: 'circle', cx: 12, cy: 12, r: 2.6, fill: 'solid', stroke: false },
  ],
  EyeOff: [
    {
      tag: 'path',
      d: 'M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6Z',
      fill: 'muted',
      primaryFill: true,
    },
    { tag: 'line', x1: 4.5, y1: 4.5, x2: 19.5, y2: 19.5 },
  ],
  FileText: [
    {
      tag: 'path',
      d: 'M6 3.5h8l4 4v11a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-13a2 2 0 0 1 2-2Z',
      fill: 'base',
      primaryFill: true,
    },
    { tag: 'line', x1: 8, y1: 11.5, x2: 15, y2: 11.5 },
    { tag: 'line', x1: 8, y1: 15, x2: 13.5, y2: 15 },
    { tag: 'polyline', points: '13.5,3.5 13.5,8 18,8' },
  ],
  FolderOpen: [
    {
      tag: 'path',
      d: 'M3.5 7A2 2 0 0 1 5.5 5H9.5l2 2.2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2V7Z',
      fill: 'muted',
      primaryFill: true,
    },
    { tag: 'line', x1: 3.5, y1: 10.5, x2: 20.5, y2: 10.5 },
  ],
  Globe: [
    { tag: 'circle', cx: 12, cy: 12, r: 8.5, fill: 'base', primaryFill: true },
    { tag: 'line', x1: 3.8, y1: 12, x2: 20.2, y2: 12 },
    { tag: 'path', d: 'M12 3.5c2.6 2.3 3.9 5.2 3.9 8.5s-1.3 6.2-3.9 8.5c-2.6-2.3-3.9-5.2-3.9-8.5s1.3-6.2 3.9-8.5Z' },
  ],
} as const satisfies Record<string, readonly IconPrimitive[]>;

export type IconName = keyof typeof ICON_DATA;
