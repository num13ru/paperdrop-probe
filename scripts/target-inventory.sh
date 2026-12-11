#!/bin/sh
# Sent to the existing Kindle shell over stdin. All operations here are read-only.

section() {
    label=$1
    shift
    printf '\n### %s\n' "$label"
    if command -v "$1" >/dev/null 2>&1; then
        "$@" 2>&1
        printf '[exit %s]\n' "$?"
    else
        printf '[missing command: %s]\n' "$1"
    fi
}

files() {
    found=1
    for path do
        if [ -r "$path" ]; then
            printf '[%s]\n' "$path"
            cat "$path" || return
            printf '\n'
            found=0
        fi
    done
    if [ "$found" = 1 ]; then
        printf '[no readable files]\n'
    fi
}

abi_files() {
    for path in /lib/ld-*.so* /lib/libc.so.* /lib/*/ld-*.so* /lib/*/libc.so.* \
        /usr/lib/ld-*.so* /usr/lib/libc.so.*; do
        if [ -e "$path" ]; then
            ls -l "$path" || return
        fi
    done
}

device_tree() {
    for path in /proc/device-tree/model /proc/device-tree/compatible; do
        if [ -r "$path" ]; then
            printf '[%s]\n' "$path"
            tr '\000' '\n' < "$path" || return
            printf '\n'
        fi
    done
}

wireless_sysfs() {
    for device in /sys/class/net/*; do
        [ -d "$device/device" ] || continue
        printf '[%s]\n' "${device##*/}"
        for link in driver subsystem; do
            if [ -L "$device/device/$link" ]; then
                printf '%s: ' "$link"
                readlink -f "$device/device/$link" || continue
            fi
        done
        files "$device/type" "$device/device/vendor" "$device/device/device" \
            "$device/device/idVendor" "$device/device/idProduct" "$device/device/modalias" \
            "$device/device/uevent" "$device/device/driver/module/version" \
            "$device/device/firmware_version" "$device/device/fw_version" || return
        if command -v ethtool >/dev/null 2>&1; then
            ethtool -i "${device##*/}"
            printf '[ethtool exit %s]\n' "$?"
        fi
    done
}

kernel_config() {
    if [ -r /proc/config.gz ] && command -v zcat >/dev/null 2>&1; then
        zcat /proc/config.gz
    else
        config=/boot/config-$(uname -r)
        if [ -r "$config" ]; then
            cat "$config"
        else
            printf '[kernel configuration unavailable]\n'
        fi
    fi
}

bluetooth() {
    if [ -d /sys/class/bluetooth ]; then
        ls /sys/class/bluetooth
    else
        printf '[Bluetooth sysfs class absent]\n'
    fi
}

section 'uname -a' uname -a
section 'uname -m' uname -m
section 'Kindle firmware' files /etc/prettyversion.txt /etc/prettyversion /etc/version.txt
section 'CPU information' cat /proc/cpuinfo
section 'Kernel build' cat /proc/version
section 'Userspace shell ELF header (first 52 bytes)' od -An -v -tx1 -N 52 "/proc/$$/exe"
section 'Userspace libc files' abi_files
section 'GNU libc version' getconf GNU_LIBC_VERSION
section 'Effective UID' id -u
section 'Loaded modules' cat /proc/modules
section 'lsmod' lsmod
section 'lsusb' lsusb
section 'ip link' ip link
section 'ip addr' ip addr
section 'ip route' ip route
section 'ip -6 addr' ip -6 addr
section 'ip -6 route' ip -6 route
section 'iw dev' iw dev
section 'iw list' iw list
section 'iw phy' iw phy
section 'iw reg get' iw reg get
section 'Network class' ls -l /sys/class/net
section 'TUN node' ls -l /dev/net/tun
section 'wlan0 driver symlink' readlink -f /sys/class/net/wlan0/device/driver
section 'Wireless Extensions' cat /proc/net/wireless
section 'Network device sysfs and driver metadata' wireless_sysfs
section 'Bluetooth sysfs' bluetooth
section 'Device tree model and compatible' device_tree
section 'Kernel configuration' kernel_config
printf '\n[collection complete]\n'
