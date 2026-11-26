# Avalanche Paths (smailloux ufa)

WorldWideView Rust data-source package for `arcgis.e06881797d16.l1`.

ArcGIS FeatureServer layer 'Avalanche_Paths' from 'Avalanche Paths'. Avalanche paths in eastern Salt Lake County. Data provided by UGRC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e06881797d164be6ab24f895d921a63a
- Service: https://services2.arcgis.com/EaEIzTgSTIYutToR/arcgis/rest/services/Avalanche_Paths/FeatureServer
- Layer: `Avalanche_Paths` (`esriGeometryPolygon`)
- Owner: `smailloux_ufa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
