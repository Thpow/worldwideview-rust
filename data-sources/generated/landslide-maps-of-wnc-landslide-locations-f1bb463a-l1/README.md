# Landslide Maps of WNC — Landslide Locations

WorldWideView Rust data-source package for `arcgis.f1bb463ad9ac.l1`.

ArcGIS FeatureServer layer 'Landslide Locations' from 'Landslide_Maps_of_WNC'. This map shows the landslide maps produced by Appalachian Landslide Consultants, PLLC as well as the current status of landslide mapping in WNC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f1bb463ad9ac4d5abed657590421a890
- Service: https://services6.arcgis.com/P3BBcmThdI9Up0u3/arcgis/rest/services/Landslide_Maps_of_WNC/FeatureServer
- Layer: `Landslide Locations` (`esriGeometryPoint`)
- Owner: `stephen@alc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
