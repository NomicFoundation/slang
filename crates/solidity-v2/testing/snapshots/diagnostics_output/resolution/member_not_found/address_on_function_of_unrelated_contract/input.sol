// SPDX-License-Identifier: MIT
pragma solidity *;

contract Other {
    function f() external {}
}

contract C {
    function missing() internal pure returns (address) {
        // Named through its contract's type, `f` is bound to no instance.
        return Other.f.address;
    }

    function present(Other other) internal pure returns (bytes4, address) {
        return (Other.f.selector, other.f.address);
    }
}
