# Panorama Buoys — Buoy Location

WorldWideView Rust data-source package for `arcgis.3aabde4c4c5c.l1`.

ArcGIS FeatureServer layer 'BuoyLocation' from 'PanoramaBuoys'. Panorama buoy locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3aabde4c4c5c4b2a92676a6933199082
- Service: https://services2.arcgis.com/pjxbUD7tOvTKhqU7/arcgis/rest/services/PanoramaBuoys/FeatureServer
- Layer: `BuoyLocation` (`esriGeometryPoint`)
- Owner: `SH_Wetland_Delineation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
