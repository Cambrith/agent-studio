cask "agent-studio" do
  version "0.1.0"
  sha256 "REPLACE_WITH_DMG_SHA256"

  url "https://github.com/Cambrith/agent-studio/releases/download/v#{version}/AgentStudio_#{version}_universal.dmg"
  name "AgentStudio"
  desc "Universal pixel-art desktop studio for monitoring local AI coding agents"
  homepage "https://github.com/Cambrith/agent-studio"

  livecheck do
    url :url
    strategy :github_latest
  end

  app "AgentStudio.app"

  zap trash: [
    "~/Library/Application Support/agent-studio",
    "~/Library/Preferences/io.github.cambrith.agent-studio.plist",
  ]
end
