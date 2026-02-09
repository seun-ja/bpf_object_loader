# BPF Object Loader

A simple call to an ebpf C++ function [`bpf_object__load`](https://docs.ebpf.io/ebpf-library/libbpf/userspace/bpf_object__load/) via a Rust binding.

## Overview

This project provides a Rust library for loading BPF objects from files.

## Requirements

- Rust compiler
- Linux kernel with BPF support
  Can be installed using the following commands:

  ```
  sudo apt update
  sudo apt install -y libbpf-dev pkg-config clang
  ```
- File path to the BPF object file
