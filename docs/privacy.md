# What goes where

| What | Where it goes | How to stop it |
|---|---|---|
| The sound in the room | He listens for his name on his own computer, and forgets it after about a second | **M** or holding the button switches the microphone off. `CLANK_WAKE=off` stops it for good |
| What you say to him | Becomes text on his own computer. The text goes to the AI you chose, with the recent conversation and his memories | Use your own AI server |
| Photos | To the AI you chose. He takes one only when a question needs it, and shows it to you | Don't ask him to look |
| His replies | To xAI to be spoken, or to OpenAI if you have no Grok key | `CLANK_VOICE=local` |
| Your face | While you talk, the robot's camera looks for it so he can turn to you. The screen says **Camera on**. Never kept or sent | `CLANK_FOLLOW=off` |
| Smart speakers | He looks for them on your network, to be jealous of. The AI is told only the type | `CLANK_RIVALS=off` |
| iPhone notifications | Straight from the phone to the screen, after you pair it. Never saved or sent to an AI | **Forget This Device** on the iPhone |
| Memories, timers and Bot jobs | In `data/`, on his own computer | Delete them while he is closed |
