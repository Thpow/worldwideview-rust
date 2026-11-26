# Flood — FEMA Flood Zones

WorldWideView Rust data-source package for `arcgis.068b34135620.l0`.

ArcGIS FeatureServer layer 'FEMA Flood Zones' from 'Flood'. Flood Map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=068b3413562045beba1489ba728279f1
- Service: https://services5.arcgis.com/N1ybEAKiuuUIL8Mz/arcgis/rest/services/Flood/FeatureServer
- Layer: `FEMA Flood Zones` (`esriGeometryPolygon`)
- Owner: `armills_muskcogis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
