#include "bittensor_subtensor.h"

_Static_assert(sizeof(BtSubtensorBoolCursor) == sizeof(BtSubtensorU16Cursor),
               "cursor size");
_Static_assert(_Alignof(BtSubtensorBoolCursor) == _Alignof(BtSubtensorU16Cursor),
               "cursor alignment");

void runtime_view_mismatch(BtSubtensorBoolCursor *active,
                           BtSubtensorU16Cursor uids) {
  *active = uids;
}
