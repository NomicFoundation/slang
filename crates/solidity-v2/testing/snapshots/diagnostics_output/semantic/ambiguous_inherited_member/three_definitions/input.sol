// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

interface J is I {
    function f() external override;
}

contract A is J {
    function f() external override {}
}

// 'A.f' overrides 'J.f', which overrides 'I.f', but 'C' inherits all three.
contract C is I, J, A {}
