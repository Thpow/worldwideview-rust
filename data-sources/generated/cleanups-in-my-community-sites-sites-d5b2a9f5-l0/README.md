# Cleanups in my Community Sites: Sites

WorldWideView Rust data-source package for `arcgis.d5b2a9f54e01.l0`.

ArcGIS FeatureServer layer 'Sites' from 'Cleanups in my Community Sites'. Cleanups in My Community (CIMC) enables you to map and list hazardous waste cleanup locations and grant areas, and drill down to details about those cleanups and grants and other, related information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5b2a9f54e014424aa324263dd32b5bf
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Cleanups_in_my_Community_Sites/FeatureServer
- Layer: `Sites` (`esriGeometryPoint`)
- Owner: `CIMC_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
