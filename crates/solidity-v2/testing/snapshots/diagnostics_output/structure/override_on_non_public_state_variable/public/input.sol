// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract A {
    function f() external view virtual returns (uint256);
}

contract B is A {
    uint256 public override f;
}
