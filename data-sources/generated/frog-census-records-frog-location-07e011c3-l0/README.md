# Frog Census Records — Frog Location

WorldWideView Rust data-source package for `arcgis.07e011c3e36f.l0`.

ArcGIS FeatureServer layer 'Frog_Location' from 'Frog Census Records'. A compilation of Frog Census records (citizen science) for the Port Phillip and Westernport CMA Region with VBA records and results of MW commissioned surveys for frogs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=07e011c3e36f4b0aa8023d096d5a50a8
- Service: https://services5.arcgis.com/ZSYwjtv8RKVhkXIL/arcgis/rest/services/Frog_Location_OpenData/FeatureServer
- Layer: `Frog_Location` (`esriGeometryPoint`)
- Owner: `MWCESRIAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
