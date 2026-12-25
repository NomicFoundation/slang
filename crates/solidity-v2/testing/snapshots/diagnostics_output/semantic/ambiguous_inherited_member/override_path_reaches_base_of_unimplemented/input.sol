// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

abstract contract B is I {
    function f() external virtual override;
}

contract C is I, B {
    function f() external override(I, B) {}
}

// 'C.f' overrides 'B.f', but also 'I.f' directly.
contract D is B, C {}
