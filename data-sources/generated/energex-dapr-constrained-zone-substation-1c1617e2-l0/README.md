# energex dapr — Constrained Zone Substation

WorldWideView Rust data-source package for `arcgis.1c1617e28213.l0`.

ArcGIS FeatureServer layer 'Constrained Zone Substation' from 'energex_dapr'. dapr

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c1617e2821343d88a59c5888e0123a4
- Service: https://services.arcgis.com/bfVzktoY0OhzQCDj/arcgis/rest/services/energex_dapr/FeatureServer
- Layer: `Constrained Zone Substation` (`esriGeometryMultipoint`)
- Owner: `AGOL_ENERGEX_ADMIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
