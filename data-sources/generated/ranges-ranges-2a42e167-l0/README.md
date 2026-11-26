# Ranges

WorldWideView Rust data-source package for `arcgis.2a42e167b89a.l0`.

ArcGIS FeatureServer layer 'ranges' from 'Ranges'. Archery and shooting ranges in Lake County, Colorado.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2a42e167b89a48ffa50d899188073d97
- Service: https://services1.arcgis.com/38PTfoP8IjlBsxZN/arcgis/rest/services/ranges/FeatureServer
- Layer: `ranges` (`esriGeometryPoint`)
- Owner: `Appraiser2018`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
