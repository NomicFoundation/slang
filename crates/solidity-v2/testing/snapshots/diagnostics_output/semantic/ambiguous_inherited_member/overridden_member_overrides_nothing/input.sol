// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract A {
    // 'A.f' has 'override' but overrides nothing.
    function f() external virtual override;
}

abstract contract B is A {
    function f() external virtual override;
}

contract C {
    function f() external virtual {}
}

abstract contract D is B, C {}
