// ---- path: main.sol
// SPDX-License-Identifier: MIT
pragma solidity *;

import {A} from "./a.sol";
import "./a.sol" as M;

contract C is A {
    // 'A' and 'M.A' name the same contract.
    function f() public override(A, M.A) {}
}

// ---- path: a.sol
// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}
