# Connect your home

"Hey Clank, turn the desk lamp off." This works through [Home Assistant](https://www.home-assistant.io), which knows most
brands of lamps and plugs.

1. In Home Assistant, open your profile, then **Security**, and make a **long-lived access token**.
2. Find the names of your devices under **Settings**, **Devices & services**, **Entities**. They look like `light.desk_lamp`.
3. Write these lines in `.env`, with your own address, token and devices:

```
CLANK_HOUSE_URL=http://homeassistant.local:8123
CLANK_HOUSE_KEY=
CLANK_HOUSE_DEVICES=light.desk_lamp, switch.coffee_machine, scene.movie_night
```

4. Start Clank again.

| Say | What happens |
|---|---|
| "Turn the coffee machine on." | On, or off |
| "Dim the desk lamp to 40." | Lights only |
| "Start movie night." | Scenes can be started |

He switches only what is on your list, and only when you ask. Lights, switches, fans, scenes and input booleans work. Locks,
garage doors and alarms never do, even if you list them. A plug is a switch too, so don't list one that could do harm, such
as a heater. He can't see whether something is on.
