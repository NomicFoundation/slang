// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() external view virtual returns (uint256) {
        return 1;
    }
}

contract B {
    function f() external view virtual returns (uint256) {
        return 2;
    }
}

contract C is A, B {
    // Overrides 'A.f' and 'B.f' without listing them.
    uint256 public override f;
}
