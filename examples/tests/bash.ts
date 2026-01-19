import { tool } from "@opencode-ai/plugin"

export default tool({
  description: "Example custom tool for bash",
  args: {
    command: tool.schema.string().describe("Command to execute"),
  },
  async execute(args) {
    // Example: Run a bash command
    return `Executing: ${args.command}`
  },
})
