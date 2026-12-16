#!/bin/bash

set -euo pipefail

apply_workload_with_broker_cluster_ip() {
    local dir=$1
    echo "Waiting for emqx pod to be ready"
    kubectl wait --for=condition=ready --timeout=20s pod/emqx
    # The MQTT trigger cannot do DNS resolution, so we need to use the IP address of the MQTT broker
    local cluster_ip
    cluster_ip=$(kubectl get svc emqx -o jsonpath='{.spec.clusterIP}')
    if [ -z "$cluster_ip" ]; then
        echo "Could not determine EMQX ClusterIP" >&2
        return 1
    fi
    sed "s/EMQX_CLUSTER_IP/$cluster_ip/g" "$dir/workloads.yaml" | kubectl apply -f -
}

# apply the workloads
echo ">>> apply workloads"
kubectl apply -f tests/workloads-common
# wait for all the pods to be ready
kubectl wait --for=condition=ready --timeout=240s pod --all

if [ "$1" == "workloads-pushed-using-spin-registry-push" ]; then
    echo "deploying spin apps pushed to registry using 'spin registry push' command"
    apply_workload_with_broker_cluster_ip "tests/workloads-pushed-using-spin-registry-push"
elif [ "$1" == "workloads-pushed-using-docker-build-push" ]; then
    echo "deploying spin apps pushed to registry using 'docker build && kind load' command"
    apply_workload_with_broker_cluster_ip "tests/workloads-pushed-using-docker-build-push"
elif [ "$1" == "workloads-pushed-using-wkg-oci-push" ]; then
    echo "deploying spin apps pushed to registry using 'wkg oci push' command"
    kubectl apply -f tests/workloads-pushed-using-wkg-oci-push
else
    echo "Invalid argument. Please provide one of the following arguments: workloads-pushed-using-spin-registry-push, workloads-pushed-using-docker-build-push, workloads-pushed-using-wkg-oci-push"
    exit 1
fi

# wait for all the pods to be ready
kubectl wait --for=condition=ready --timeout=240s pod --all

# get and describe all the pods
echo ">>> Pods:"
kubectl get pods -o wide
kubectl describe pods

# get and describe all the deployments
echo ">>> Deployments:"
kubectl get deployments -o wide
kubectl describe deployments

# get and describe all the services
echo ">>> Services:"
kubectl get services -o wide
kubectl describe services

