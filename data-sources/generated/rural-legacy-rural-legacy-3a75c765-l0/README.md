# Rural

WorldWideView Rust data-source package for `arcgis.3a75c765c503.l0`.

ArcGIS FeatureServer layer 'Rural_Legacy' from 'Rural Legacy'. Maryland’s Rural Legacy Program provides funding to preserve large, contiguous tracts of land and to enhance natural resource, agricultural, forestry and environmental protection while supporting a sustainable land base for natural resource based industries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a75c765c5034a0db7abad4c3acc2f29
- Service: https://services7.arcgis.com/3BMWkdyrt45RNCrq/arcgis/rest/services/Rural_Legacy/FeatureServer
- Layer: `Rural_Legacy` (`esriGeometryPolygon`)
- Owner: `gormanglenn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
