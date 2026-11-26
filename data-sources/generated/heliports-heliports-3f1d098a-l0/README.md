# Heliports (City Of Pasadena CAGIS)

WorldWideView Rust data-source package for `arcgis.3f1d098a322a.l0`.

ArcGIS FeatureServer layer 'Heliports' from 'Heliports'. Location of rooftop heliports in Pasadena, CA

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f1d098a322a4492aff5cbefc795d6bf
- Service: https://services2.arcgis.com/zNjnZafDYCAJAbN0/arcgis/rest/services/Heliports/FeatureServer
- Layer: `Heliports` (`esriGeometryPoint`)
- Owner: `CityOfPasadenaCAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
