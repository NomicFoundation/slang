// ---- path: main.sol

// SPDX-License-Identifier: MIT
pragma solidity *;

// A symbol imported from a missing file is reported at the import only.
import {L} from "lib/missing.sol";

contract Main {
    using L for uint256;
}
