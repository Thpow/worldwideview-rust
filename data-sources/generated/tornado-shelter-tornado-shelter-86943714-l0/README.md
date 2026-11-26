# Tornado Shelter

WorldWideView Rust data-source package for `arcgis.869437149b0a.l0`.

ArcGIS FeatureServer layer 'Tornado_Shelter' from 'Tornado Shelter'. This dataset provides the locations of designated tornado shelters within the City of Montgomery. It includes information on shelter accessibility and availability to help residents find safe locations during severe weather events.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=869437149b0a4b93ab2dd0d1465c48d1
- Service: https://services7.arcgis.com/xNUwUjOJqYE54USz/arcgis/rest/services/Tornado_Shelter/FeatureServer
- Layer: `Tornado_Shelter` (`esriGeometryPoint`)
- Owner: `hnam-gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
