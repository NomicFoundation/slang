// SPDX-License-Identifier: MIT
pragma solidity *;

// `msg.value` is available in `payable` functions, and in those that no call
// reaches directly.
library L {
    function inLibrary() public view returns (uint256) {
        return msg.value;
    }
}

function free() view returns (uint256) {
    return msg.value;
}

contract C {
    uint256 x;

    constructor() payable {
        x = msg.value;
    }

    receive() external payable {
        x = msg.value;
    }

    function payable_() public payable {
        x = msg.value;
    }

    function internal_() internal view returns (uint256) {
        return msg.value;
    }

    function private_() private view returns (uint256) {
        return msg.value;
    }

    function indirectly() public view returns (uint256) {
        return internal_() + private_() + free();
    }

    function inAssembly() public view returns (uint256 value) {
        assembly {
            value := callvalue()
        }
    }
}
