# Lake Reference Points

WorldWideView Rust data-source package for `arcgis.e5d46fe44e62.l0`.

ArcGIS FeatureServer layer 'Reference Points' from 'Lake Reference Points'. Open data feature service contains popular reference points related to water recreation. Updated 7/1/2019

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5d46fe44e624e359eae4b79e2680fa2
- Service: https://services6.arcgis.com/ikurHvtarxfN6u3u/arcgis/rest/services/Lake_Reference_Points/FeatureServer
- Layer: `Reference Points` (`esriGeometryPoint`)
- Owner: `gis_valley_county_2016`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
