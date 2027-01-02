const NAMES = {
  "claude-code": "Claude Code",
  codex: "Codex",
  antigravity: "Antigravity",
  "grok-build": "Grok Build",
  opencode: "OpenCode",
  "t3-code": "T3 Code",
  cmux: "cmux",
  orca: "Orca",
  herdr: "Herdr",
};
export type ToolId = keyof typeof NAMES;
export const TOOLS = Object.keys(NAMES) as ToolId[];
export const toolName = (id: ToolId) => NAMES[id];

export const ToolIcon = ({ id }: { id: ToolId }) => (
  <img
    className="tool"
    src={`/assets/tools/${id}.webp`}
    width={128}
    height={128}
    alt=""
    loading="lazy"
  />
);
