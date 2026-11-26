# National Airspace Efficiency Map — NAS Efficiency

WorldWideView Rust data-source package for `arcgis.84bcb1ac26ba.l0`.

ArcGIS FeatureServer layer 'NAS Efficiency' from 'National Airspace Efficiency Map'. Live updating aviation efficiency map based on wind, flight category, and density altitude data calculated from METAR data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84bcb1ac26ba42889b367c7f2c03a084
- Service: https://services9.arcgis.com/RYFGhJX1nW62699X/arcgis/rest/services/National_Airspace_Efficiency_Map/FeatureServer
- Layer: `NAS Efficiency` (`esriGeometryPoint`)
- Owner: `ZUCKC@erau.edu_erau_arcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
