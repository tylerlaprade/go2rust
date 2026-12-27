package asks

import (
	"crypto"
	"image"
	"main/starts"
	"strings"
)

func init() {
	if crypto.SHA256.Available() {
		starts.Add("asks, after SHA-256,")
	}
	_, format, _ := image.DecodeConfig(strings.NewReader("GIF89a\x01\x00\x01\x00\x00\x00\x00"))
	if format != "" {
		starts.Add("asks, after " + format + ",")
	}
}
