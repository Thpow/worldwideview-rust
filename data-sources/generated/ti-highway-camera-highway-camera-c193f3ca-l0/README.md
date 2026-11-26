# TI - Highway Camera: Highway Camera

WorldWideView Rust data-source package for `arcgis.c193f3caf9cb.l0`.

ArcGIS FeatureServer layer 'Highway Camera' from 'TI - Highway Camera'. This feature service contains data pertinent to the highway traffic camera information as administered by the Department of Transportation and Infrastructure. The data within this feature service is for illustration purposes only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c193f3caf9cb4275b140f2094d66943d
- Service: https://services8.arcgis.com/aCyQID5qQcyrJMm2/arcgis/rest/services/TI_HighwayCamera/FeatureServer
- Layer: `Highway Camera` (`esriGeometryPoint`)
- Owner: `JonathanPelley@gov.nl.ca_GNL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
