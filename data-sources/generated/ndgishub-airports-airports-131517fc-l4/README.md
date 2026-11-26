# Ndgishub Airports

WorldWideView Rust data-source package for `arcgis.131517fc0e08.l4`.

ArcGIS FeatureServer layer 'Airports' from 'NDGISHUB Airports'. The dataset provides users with information about airport locations and attributes and can be used for national and regional analysis applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=131517fc0e0844c8a371c81349dc358b
- Service: https://services1.arcgis.com/GOcSXpzwBHyk2nog/arcgis/rest/services/NDGISHUB_Airports/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `NDGISHub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
