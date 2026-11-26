# Calais Base Map — Building Points

WorldWideView Rust data-source package for `arcgis.308689652837.l0`.

ArcGIS FeatureServer layer 'Building Points' from 'Calais_Base_Map'. Data for the Town of Calais, VT web map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=308689652837413a8ac6565df4c50335
- Service: https://services2.arcgis.com/934qKLCgD0ZN6Uo0/arcgis/rest/services/Calais_Base_Map/FeatureServer
- Layer: `Building Points` (`esriGeometryPoint`)
- Owner: `CentralVTRPC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
