#!/usr/bin/env bash
# Codec-only check (docs/CODEC_CHECK.md): a codec that has no station is
# checked against the frames of the reference stations.
#
# Usage: codec.sh <standard> <client> <server> [<server> ...]
#        e.g. codec.sh iec104 lib60870 lib60870 openmuc wendy512 cbsigma part5
#             LINK_MODE=balanced codec.sh iec101 lib60870 lib60870 cbsigma digitalpetri
#
# For each server, every case of tests/<standard>/cases.tsv runs with the
# client, through scripts/frame-relay.py, which records the frames. Then
# scripts/codec_compare.py has the codec image decode every ASDU the server
# sent and the client reported, and encode the client's ASDU document, and
# compares both with what the server sent and what the client decoded. The
# expected outcome of a case does not matter here (scripts/interop.sh judges
# it), only that three implementations agree on each ASDU.
#
# Scenario ids of results.json: <standard>[.<link mode>].codec.<id of the
# case>; the client of a result is the codec (<standard>-roboplc), its server
# the station that sent the frames; the reference client is in the reason.
#
# Environment: REGISTRY, VERSION (image tag, default dev), VERBOSE=1,
#              REPORT_DIR (keeps results.json and every frame when set),
#              CODEC (default roboplc), CODEC_IMAGE.

set -uo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
# shellcheck source=scripts/lib.sh
source "${SCRIPT_DIR}/lib.sh"

[[ $# -ge 3 ]] || { echo "usage: codec.sh <standard> <client> <server> [<server> ...]" >&2; exit 2; }
STANDARD="$1" CLIENT="$2"; shift 2
SERVERS=("$@")
case "${STANDARD}" in
    iec101|iec104) ;;
    *) echo "codec.sh: iec101 or iec104" >&2; exit 2 ;;
esac
set_link_mode
CODEC="${CODEC:-roboplc}"
CODEC_IMAGE="${CODEC_IMAGE:-${REGISTRY}/iec60870-5-interop-codec-${CODEC}:${VERSION}}"
# The relay runs in the Python image of the IEC 102 meter (versions.yaml).
RELAY_IMAGE="${RELAY_IMAGE:-${BASE_REGISTRY:-docker.io/library}/python:3.12-slim-bookworm@sha256:44cf1793efa7c7a476bb0f2cff81443f4a072c90c1cb127e2924933daa3e8c64}"
CASES="${ROOT}/tests/${STANDARD}/cases.tsv"
PORT=2404
[[ "${STANDARD}" == iec101 ]] && PORT=2401
ID_PREFIX="${STANDARD}${LINK_MODE:+.${LINK_MODE}}.codec."
require_tools
WORK=$(mktemp -d)
chmod 777 "${WORK}"
trap 'results_abort; rm -rf "${WORK}"; cleanup' EXIT
results_open "codec-${STANDARD}${LINK_MODE:+-${LINK_MODE}}-${CODEC}" "${REPORT_DIR:-${WORK}}" \
    "VERSION=${VERSION}${LINK_MODE:+ LINK_MODE=${LINK_MODE}} scripts/codec.sh ${STANDARD} ${CLIENT} ${SERVERS[*]}"
network_up

for adapter in "${CLIENT}" "${SERVERS[@]}"; do
    caps="${WORK}/caps-${adapter}.json"
    [[ -f "${caps}" ]] && continue
    docker run --rm "$(image_of "${adapter}")" print-capabilities > "${caps}" 2>/dev/null
    implementation "${STANDARD}-${adapter}" "${caps}"
done
docker run --rm "${CODEC_IMAGE}" print-capabilities > "${WORK}/caps-codec.json" \
    || { log "no codec image ${CODEC_IMAGE}"; exit 2; }
CODEC_VERSION=$(jq -r .upstream "${WORK}/caps-codec.json")
if [[ -n "${RESULT_FILE}" ]]; then
    jq -c --arg n "${STANDARD}-${CODEC}" '{kind: "implementation", name: $n, version: .upstream,
        upstream: .name, revision: .revision, license: .license, independent: true}' \
        "${WORK}/caps-codec.json" >> "${RESULT_FILE}"
fi
# tests/codec/known-differences.tsv: what this codec at this version is known
# to get wrong; a case with nothing else is a known difference, never a pass.
KNOWN_DIFFERENCES="${KNOWN_DIFFERENCES:-${ROOT}/tests/codec/known-differences.tsv}"
KNOWN=0
: > "${WORK}/reproduced"
log "codec ${CODEC}: upstream $(jq -r .upstream "${WORK}/caps-codec.json"); client ${CLIENT}; servers ${SERVERS[*]}"

# IEC 101: the link flags of a case (its field sizes), which the server and
# the relay get too.
link_flags() {
    local out=() i args=("$@")
    [[ "${STANDARD}" == iec101 ]] || return 0
    for ((i = 0; i < ${#args[@]}; i++)); do
        case "${args[i]}" in
            --link-address|--link-address-size|--cot-size|--ca-size|--ioa-size)
                out+=("${args[i]}" "${args[i + 1]:-}"); i=$((i + 1)) ;;
        esac
    done
    echo "${out[*]:-}"
}

# flag_value <flag> <default> <operation...>: the value of a flag of the operation.
flag_value() {
    local flag="$1" def="$2" i; shift 2
    local args=("$@")
    for ((i = 0; i < ${#args[@]}; i++)); do
        [[ "${args[i]}" == "${flag}" ]] && { echo "${args[i + 1]:-}"; return 0; }
    done
    echo "${def}"
}

# sizes_supported <operation...>: as in scripts/interop.sh, the client and
# the server list every field size of the operation (a link address size of
# 0 only in balanced mode), and an unbalanced client without
# unbalancedCommonAddress is asked for no request whose common address is
# not the link address.
sizes_supported() {
    [[ "${STANDARD}" == iec101 ]] || return 0
    local f flag key def size a ca la
    for f in --link-address-size:linkAddressSizes:1 --cot-size:cotSizes:1 --ca-size:caSizes:1 --ioa-size:ioaSizes:2; do
        IFS=: read -r flag key def <<<"${f}"
        size=$(flag_value "${flag}" "${def}" "$@")
        [[ "${flag}" == --link-address-size && "${size}" == 0 && "${LINK_MODE}" != balanced ]] && return 1
        for a in "${CLIENT}" "${SERVER}"; do
            if jq -e --arg k "${key}" 'has($k)' "${WORK}/caps-${a}.json" >/dev/null 2>&1; then
                jq -e --arg k "${key}" --argjson v "${size}" '.[$k] | index($v) != null' "${WORK}/caps-${a}.json" >/dev/null 2>&1 || return 1
            elif [[ "${size}" != "${def}" ]]; then
                return 1
            fi
        done
    done
    if [[ "${LINK_MODE}" == unbalanced && "$1" != connect && "$1" != monitor ]] \
        && ! jq -e '.features.unbalancedCommonAddress == true' "${WORK}/caps-${CLIENT}.json" >/dev/null 2>&1; then
        ca=$(flag_value --common-address 1 "$@"); la=$(flag_value --link-address 1 "$@")
        [[ "${ca}" == "${la}" ]] || return 1
    fi
    return 0
}

# station <server> <link flags>: a server and a relay in front of it for this
# set of link flags, started once; prints the relay's name and sets FRAMES.
station() {
    local server="$1" flags="$2" tag name relay dir size=1 waited=0
    tag="l$(cksum <<<"${flags}" | cut -d' ' -f1)"
    name=$(SERVER_TAG="${tag}" server_name "${server}")
    relay="relay-${name}"
    dir="${WORK}/relay-${server}-${tag}"
    FRAMES="${dir}/frames.txt"
    if ! docker inspect "${name}" >/dev/null 2>&1; then
        # shellcheck disable=SC2086
        name=$(SERVER_TAG="${tag}" start_server "${server}" ${flags}); wait_ready "${name}" || return 1
        mkdir -p "${dir}"; chmod 777 "${dir}"; : > "${FRAMES}"; chmod 666 "${FRAMES}"
        [[ "${flags}" =~ --link-address-size\ ([0-9]) ]] && size="${BASH_REMATCH[1]}"
        docker run -d --name "${relay}" --network "${NETWORK}" --label "iec60870-5-interop.run=${RUN_ID}" \
            -v "${SCRIPT_DIR}/frame-relay.py:/relay.py:ro" -v "${dir}:/out" "${RELAY_IMAGE}" \
            python3 -I /relay.py --listen "${PORT}" --target "${name}:${PORT}" --standard "${STANDARD}" \
            --link-address-size "${size}" --out /out/frames.txt --ready /out/ready >/dev/null
        until [[ -f "${dir}/ready" ]]; do
            (( waited++ > 100 )) && { log "relay ${relay} not ready"; docker logs "${relay}" >&2; return 1; }
            sleep 0.1
        done
    fi
    echo "${relay}"
}

for server in "${SERVERS[@]}"; do
    SERVER="${server}"
    runs="${WORK}/runs-${server}"
    mkdir -p "${runs}"
    n=0
    while IFS=$'\t' read -r case_id _state _exit _summary _needs operation; do
        [[ -z "${case_id}" || "${case_id}" == \#* ]] && continue
        n=$((n + 1))
        # shellcheck disable=SC2086
        sizes_supported ${operation} || continue
        # shellcheck disable=SC2086
        flags=$(link_flags ${operation})
        relay=$(station "${server}" "${flags}") || exit 1
        # station ran in a subshell: FRAMES is recomputed here.
        FRAMES="${WORK}/relay-${server}-l$(cksum <<<"${flags}" | cut -d' ' -f1)/frames.txt"
        before=$(wc -l < "${FRAMES}")
        # shellcheck disable=SC2086
        run_client "${CLIENT}" ${operation} --host "${relay}" > "${runs}/${n}.doc"
        # The relay records a frame before it passes it on, so the frames of
        # the case are in the file once the client has returned.
        tail -n +"$((before + 1))" "${FRAMES}" > "${runs}/${n}.frames"
        echo "${case_id}" > "${runs}/${n}.id"
        echo "${flags}" > "${runs}/${n}.flags"
    done < "${CASES}"
    [[ -n "${REPORT_DIR:-}" ]] && cp -R "${runs}" "${REPORT_DIR}/codec-${STANDARD}${LINK_MODE:+-${LINK_MODE}}-${server}"

    if ! python3 "${SCRIPT_DIR}/codec_compare.py" --image "${CODEC_IMAGE}" --standard "${STANDARD}" \
            --codec "${CODEC}" --codec-version "${CODEC_VERSION}" --known "${KNOWN_DIFFERENCES}" \
            --runs "${runs}" > "${WORK}/judged-${server}.jsonl"; then
        at "${ID_PREFIX}harness" "${STANDARD}-${CODEC}" "${STANDARD}-${server}"
        result infra-error "codec_compare.py failed for ${server}"
        FAIL=$((FAIL + 1))
    fi
    log "${server}: types compared: $(jq -rs '[.[].types[]] | unique | join(" ")' "${WORK}/judged-${server}.jsonl")"
    while IFS= read -r line; do
        id=$(jq -r .id <<<"${line}") outcome=$(jq -r .outcome <<<"${line}") reason=$(jq -r .reason <<<"${line}")
        at "${ID_PREFIX}${id#case.}" "${STANDARD}-${CODEC}" "${STANDARD}-${server}"
        pair="${CODEC} on ${server} (client ${CLIENT}): ${id}"
        case "${outcome}" in
            pass) ok "${pair}" ;;
            fail) fail "${pair}: ${reason}" ;;
            known-difference)
                KNOWN=$((KNOWN + 1))
                result known-difference "${reason}" "$(jq -r '.waivers | join(",")' <<<"${line}")"
                jq -r '.waivers[]' <<<"${line}" >> "${WORK}/reproduced"
                [[ -n "${VERBOSE:-}" ]] && log "known difference: ${pair}: ${reason}" ;;
            *) result "${outcome}" "${reason:-no ASDU of the case to compare (client ${CLIENT})}" ;;
        esac
    done < "${WORK}/judged-${server}.jsonl"
    cleanup; network_up
done

# A known difference that no case showed is a stale entry: a failure.
RESULT_ID=""
while IFS=$'\t' read -r k_codec k_version k_standard _ k_text k_id k_url; do
    [[ -z "${k_codec}" || "${k_codec}" == \#* ]] && continue
    [[ "${k_codec}" == "${CODEC}" && "${k_version}" == "${CODEC_VERSION}" ]] || continue
    [[ "${k_standard}" == "*" || "${k_standard}" == "${STANDARD}" ]] || continue
    if grep -qxF "${k_id}" "${WORK}/reproduced"; then
        waiver "${k_id}" "${STANDARD}-${CODEC}" "${k_url}" true
    else
        waiver "${k_id}" "${STANDARD}-${CODEC}" "${k_url}" false
        at "${ID_PREFIX}waiver.stale" "${STANDARD}-${CODEC}"
        fail "known difference of ${CODEC} did not show: ${k_text}"
        log "    remove it from tests/codec/known-differences.tsv"
    fi
done < "${KNOWN_DIFFERENCES}"

SKIPPED=0
finish
