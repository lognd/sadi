# 7. Troubleshooting

Status: current

- Port not listed: check the udev rules and group membership (tutorial 3), then
  re-plug.
- Missing or garbled packets: the decoder resyncs on the sync byte and tail;
  see [device/codec.md](../device/codec.md). More than 4096 queued bytes means
  host saturation; purge and restart the stream.
- No answer to Query: the board may run the other protocol (v1.003 versus
  v3.41); see [device/v3.md](../device/v3.md).
- Unexpected values: confirm the ADC range code and that inputs are inside it.
