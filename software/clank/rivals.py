import threading

SERVICES = ("_googlecast._tcp.local.", "_airplay._tcp.local.", "_amzn-alexa._tcp.local.")


def kind(service, details):
    model = f"{details.get('md', '')} {details.get('model', '')}".lower()
    if "amzn" in service:
        return "Amazon Alexa speaker"
    if "audioaccessory" in model:
        return "Apple HomePod"
    if "googlecast" in service and ("home" in model or "nest" in model):
        return "Google Home speaker"
    return None


class Lookout:
    """Listens for smart speakers announcing themselves on the home network. Device names are not kept."""

    def __init__(self, on_rival):
        self.on_rival, self.seen, self.lock = on_rival, set(), threading.Lock()

    def start(self):
        from zeroconf import ServiceBrowser, Zeroconf

        self.network = Zeroconf()
        self.browser = ServiceBrowser(self.network, list(SERVICES), self)

    def add_service(self, network, service, name):
        info = network.get_service_info(service, name)
        found = info.decoded_properties if info else {}
        self.notice(kind(service, {key: value or "" for key, value in found.items()}))

    def notice(self, rival):
        with self.lock:
            new = rival and rival not in self.seen
            self.seen.add(rival)
        if new:
            self.on_rival(rival)

    def update_service(self, *_):
        pass

    def remove_service(self, *_):
        pass
