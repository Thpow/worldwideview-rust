# Map A Existing Land Use — State Highways

WorldWideView Rust data-source package for `arcgis.f8d3139badce.l1`.

ArcGIS FeatureServer layer 'State Highways' from 'Map A_Existing Land Use_WFL1'. Map A from the Comprehensive Plan. Existing land use determined from parcels information and satellite imagery.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f8d3139badce45928f4db35c4dbbf24a
- Service: https://services5.arcgis.com/HJ1Z3NQLG9PpeyHj/arcgis/rest/services/Map_A_Existing_Land_Use_WFL1/FeatureServer
- Layer: `State Highways` (`esriGeometryPolyline`)
- Owner: `rporth1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
