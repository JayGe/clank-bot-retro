import re

SOUNDS = ("pause", "laugh", "chuckle", "sigh", "tsk", "exhale")
STYLES = ("whisper", "emphasis")

STYLE = re.compile(r"</?\s*([a-zA-Z-]+)\s*>")
SOUND = re.compile(rf"\[({'|'.join(SOUNDS)})\]", re.I)


def tidy(text):
    return re.sub(r"\s+([.,!?])", r"\1", re.sub(r"\s+", " ", text)).strip()


def speakable(text):
    return tidy(STYLE.sub(lambda tag: tag[0].lower() if tag[1].lower() in STYLES else "", text))


def plain(text):
    return tidy(STYLE.sub("", SOUND.sub("", text)))
