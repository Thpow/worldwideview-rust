# County Boundary (Napa County GIS)

WorldWideView Rust data-source package for `arcgis.46b7360daecc.l0`.

ArcGIS FeatureServer layer 'County Boundary' from 'County Boundary'. Boundary of the County of Napa developed using the California Government Code 23128 descriptions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=46b7360daecc4ce6a3a62d8d91f074c9
- Service: https://services1.arcgis.com/Ko5rxt00spOfjMqj/arcgis/rest/services/County_Boundary_Public/FeatureServer
- Layer: `County Boundary` (`esriGeometryPolygon`)
- Owner: `Napa_County_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
