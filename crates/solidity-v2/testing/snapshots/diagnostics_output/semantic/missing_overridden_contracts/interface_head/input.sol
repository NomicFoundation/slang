// SPDX-License-Identifier: MIT
pragma solidity *;

interface A {
    function f() external returns (uint256);
    function g() external returns (uint256);
    function h() external returns (uint256);
}

interface B {
    function f() external returns (uint256);
    function g() external returns (uint256);
    function h() external returns (uint256);
}

interface C is A, B {
    function f() external override returns (uint256);
    function g() external override(B) returns (uint256);
    function h() external override(A, B) returns (uint256);
}
