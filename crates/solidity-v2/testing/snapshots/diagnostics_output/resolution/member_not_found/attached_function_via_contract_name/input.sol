// SPDX-License-Identifier: MIT
pragma solidity *;

library L {
    function f(C c) internal pure returns (C) {
        return c;
    }
}

contract C {
    using L for C;

    function missing() public pure {
        // A function attached to a contract type is reached through a value
        // of the type, not through the contract's name.
        C.f;
    }

    function present(C c) public pure {
        c.f();
    }
}
