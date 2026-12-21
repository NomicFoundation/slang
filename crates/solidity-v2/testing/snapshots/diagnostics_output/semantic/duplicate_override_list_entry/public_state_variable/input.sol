// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() external view virtual returns (uint256) {
        return 1;
    }
}

contract C is A {
    // Lists 'A' twice.
    uint256 public override(A, A) f;
}
