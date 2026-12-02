// Disposable loopback service and fixed-scope probe for the isolated CI fixture.
// No production endpoint, arbitrary URL, listener on external interfaces or secrets.
package main

import (
	"crypto/rand"
	"encoding/hex"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/netip"
	"net/url"
	"os"
	"time"
)

const servicePort = "18081"
const proxyAddress = "127.0.0.1:18082"

func fixtureService() {
	listener, err := net.Listen("tcp4", "127.0.0.1:"+servicePort)
	if err != nil {
		os.Exit(2)
	}
	server := &http.Server{
		ReadHeaderTimeout: 2 * time.Second,
		WriteTimeout: 2 * time.Second,
		Handler: http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			nonce := r.URL.Query().Get("nonce")
			raw, err := hex.DecodeString(nonce)
			if r.Method != http.MethodGet || r.URL.Path != "/fixture" || err != nil || len(raw) != 16 {
				http.NotFound(w, r)
				return
			}
			w.Header().Set("Content-Type", "text/plain")
			w.Header().Set("Cache-Control", "no-store")
			fmt.Fprint(w, "easy-tailscale-fixture:"+nonce)
		}),
	}
	if server.Serve(listener) != nil {
		os.Exit(2)
	}
}

// 0 = expected HTTP reply; 1 = transport unavailable; 2 = invalid test/response.
// A stopped-daemon negative check may accept only code 1.
func fixtureProbe(target string, useProxy bool) int {
	ip, err := netip.ParseAddr(target)
	if err != nil || !ip.Is4() {
		return 2
	}
	if useProxy {
		if !netip.MustParsePrefix("100.64.0.0/10").Contains(ip) {
			return 2
		}
	} else if target != "127.0.0.1" {
		return 2
	}
	nonce := make([]byte, 16)
	if _, err := rand.Read(nonce); err != nil {
		return 2
	}
	challenge := hex.EncodeToString(nonce)
	transport := &http.Transport{DisableKeepAlives: true}
	if useProxy {
		transport.Proxy = http.ProxyURL(&url.URL{Scheme: "socks5", Host: proxyAddress})
	}
	defer transport.CloseIdleConnections()
	client := &http.Client{
		Transport: transport,
		Timeout: 4 * time.Second,
		CheckRedirect: func(*http.Request, []*http.Request) error {
			return http.ErrUseLastResponse
		},
	}
	response, err := client.Get("http://" + net.JoinHostPort(target, servicePort) + "/fixture?nonce=" + challenge)
	if err != nil {
		return 1
	}
	defer response.Body.Close()
	body, err := io.ReadAll(io.LimitReader(response.Body, 128))
	if err != nil || response.StatusCode != http.StatusOK || string(body) != "easy-tailscale-fixture:"+challenge {
		return 2
	}
	return 0
}
