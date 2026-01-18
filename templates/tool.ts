import { tool } from "@opencode-ai/plugin"

export default tool({
  description: "{{description}}",
  args: {},
  async execute(args) {
    // Your tool logic here
    return "Tool executed"
  },
})
