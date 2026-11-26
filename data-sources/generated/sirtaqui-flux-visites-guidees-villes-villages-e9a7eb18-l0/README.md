# Sirtaqui FLUX — Visites Guidees Villes Villages

WorldWideView Rust data-source package for `arcgis.e9a7eb187182.l0`.

ArcGIS FeatureServer layer 'VISITES_GUIDEES_VILLES_VILLAGES' from 'SIRTAQUI_FLUX'. Flux opendata du SIRTAQUI mis à jour mensuellement, en provenance de datalocale.fr

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9a7eb1871824a3d9efb85e6b4c96618
- Service: https://services3.arcgis.com/UKtII1EgVcU9HY68/arcgis/rest/services/SIRTAQUI_FLUX/FeatureServer
- Layer: `VISITES_GUIDEES_VILLES_VILLAGES` (`esriGeometryPoint`)
- Owner: `arnaudleboucher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
