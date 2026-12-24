// IntelliJ IDEA may already listen on 127.0.0.1:9876. Bound to all addresses, Karma does not notice and Chrome reaches
// the IDE instead; bound to the same address, Karma moves on to the next free port.
config.set({ listenAddress: "127.0.0.1", hostname: "127.0.0.1" });
