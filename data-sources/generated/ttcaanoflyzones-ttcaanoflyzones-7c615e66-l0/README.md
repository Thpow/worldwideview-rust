# TTCAA No Fly Zones

WorldWideView Rust data-source package for `arcgis.7c615e66d06f.l0`.

ArcGIS FeatureServer layer 'TTCAANoFlyZones' from 'TTCAANoFlyZones'. An overview of the current No Fly Zones in Trinidad and Tobago.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c615e66d06f4107a785312c675c2b7c
- Service: https://services1.arcgis.com/NUSHso3rgWERZOFF/arcgis/rest/services/TTCAA_WFL1/FeatureServer
- Layer: `TTCAANoFlyZones` (`esriGeometryPolygon`)
- Owner: `glalla_uwi2017`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
