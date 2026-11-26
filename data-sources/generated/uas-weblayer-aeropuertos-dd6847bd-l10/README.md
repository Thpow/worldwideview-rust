# UAS Weblayer — Aeropuertos

WorldWideView Rust data-source package for `arcgis.dd6847bda9c3.l10`.

ArcGIS FeatureServer layer 'AEROPUERTOS' from 'UAS_WEBLAYER'. Visualización de ZNVD, restricción de aeropuertos y helipuertos.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd6847bda9c34cfe90c4c957ae8df7ea
- Service: https://services7.arcgis.com/oJtolNh5k8HxCVtB/arcgis/rest/services/UAS_WEBLAYER/FeatureServer
- Layer: `AEROPUERTOS` (`esriGeometryPoint`)
- Owner: `jaime.rodriguez_Aerocivil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
