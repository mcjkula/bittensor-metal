#include "bittensor_metal_node_subtensor.h"

_Static_assert(sizeof(BittensorMetalNodeSubtensorSubtensorModuleActiveCursor) ==
               sizeof(BittensorMetalNodeSubtensorSystemExtrinsicDataCursor), "cursor size");
_Static_assert(_Alignof(BittensorMetalNodeSubtensorSubtensorModuleActiveCursor) ==
               _Alignof(BittensorMetalNodeSubtensorSystemExtrinsicDataCursor), "cursor alignment");

void runtime_view_mismatch(BittensorMetalNodeSubtensorSubtensorModuleActiveCursor *active,
                           BittensorMetalNodeSubtensorSystemExtrinsicDataCursor extrinsic_data) {
  *active = extrinsic_data;
}
