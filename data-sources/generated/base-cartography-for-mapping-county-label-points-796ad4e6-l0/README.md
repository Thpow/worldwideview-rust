# Base Cartography For Mapping — County Label Points

WorldWideView Rust data-source package for `arcgis.796ad4e626c4.l0`.

ArcGIS FeatureServer layer 'County_Label_Points' from 'Base Cartography For Mapping'. Cartographic boundaries for county, state, and Public Health Preparedness Districts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=796ad4e626c4432da0240b50f6a660ff
- Service: https://services5.arcgis.com/f2aRfVsQG7TInso2/arcgis/rest/services/BaseCarto/FeatureServer
- Layer: `County_Label_Points` (`esriGeometryPoint`)
- Owner: `JamBlack@health.in.gov_ISDH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
