# Boat Access

WorldWideView Rust data-source package for `arcgis.a4727f19fa11.l0`.

ArcGIS FeatureServer layer 'Boat Access' from 'Boat Access'. Open data feature service contains popular boat access points, delineated as private or public. Updated 7/1/2019

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4727f19fa1141f8aa7a2c2506564e78
- Service: https://services6.arcgis.com/ikurHvtarxfN6u3u/arcgis/rest/services/BoatAccess/FeatureServer
- Layer: `Boat Access` (`esriGeometryPoint`)
- Owner: `gis_valley_county_2016`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
