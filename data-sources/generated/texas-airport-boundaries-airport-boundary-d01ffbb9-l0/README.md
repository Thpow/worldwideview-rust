# Texas Airport Boundaries — Airport Boundary

WorldWideView Rust data-source package for `arcgis.d01ffbb96b41.l0`.

ArcGIS FeatureServer layer 'Airport Boundary' from 'Texas Airport Boundaries'. Statewide polygon layer of airport ownership boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d01ffbb96b4148a0b65c6a09ce6c8f45
- Service: https://services.arcgis.com/KTcxiTD9dsQw4r7Z/arcgis/rest/services/Texas_Airport_Boundaries/FeatureServer
- Layer: `Airport Boundary` (`esriGeometryPolygon`)
- Owner: `TPP_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
