// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

abstract contract A {
    // 'A.f' has 'override' but overrides nothing.
    function f() external virtual override;
}

abstract contract C is A, I {}
