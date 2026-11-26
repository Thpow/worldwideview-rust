# Sentiers RNMV — Facilities

WorldWideView Rust data-source package for `arcgis.27000a8d7eab.l5`.

ArcGIS FeatureServer layer 'Facilities' from 'Sentiers_RNMV'. Données en lien avec les sentiers présents sur la réserve naturelle des Montagnes-Vertes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27000a8d7eab4c5997dbf547ebfc5333
- Service: https://services.arcgis.com/etzrVYxPRxn7Nirj/arcgis/rest/services/Sentiers_RNMV/FeatureServer
- Layer: `Facilities` (`esriGeometryPoint`)
- Owner: `PUB_QC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
