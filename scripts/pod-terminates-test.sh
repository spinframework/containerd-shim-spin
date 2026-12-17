#!/bin/bash

set -euo pipefail

## test that the workload pods can be terminated
kubectl delete pod -l app=wasm-spin --timeout 60s
kubectl delete pod -l app=spin-keyvalue --timeout 60s
kubectl delete pod -l app=spin-outbound-redis --timeout 60s
kubectl delete pod -l app=spin-multi-trigger-app --timeout 60s
kubectl delete pod -l app=spin-mqtt-message-logger --timeout 60s

