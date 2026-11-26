# Bremer — Mountains

WorldWideView Rust data-source package for `arcgis.98430f919fbb.l20`.

ArcGIS FeatureServer layer 'Mountains' from 'Bremer'. This Bremer web map service is for the Bremer Catchment Map Journal

- ArcGIS item: https://www.arcgis.com/home/item.html?id=98430f919fbb4b6db7b6717b0a65b5e0
- Service: https://services1.arcgis.com/HrMiNYsSqqPpLTDE/arcgis/rest/services/Bremer/FeatureServer
- Layer: `Mountains` (`esriGeometryPoint`)
- Owner: `wetlands_qgsp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
