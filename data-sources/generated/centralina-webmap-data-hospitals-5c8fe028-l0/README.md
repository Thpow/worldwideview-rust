# Centralina Webmap Data — Hospitals

WorldWideView Rust data-source package for `arcgis.5c8fe0285d65.l0`.

ArcGIS FeatureServer layer 'Hospitals' from 'Centralina_Webmap_Data'. Centralina web app data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c8fe0285d654545a2dcd99800ade450
- Service: https://services8.arcgis.com/y16WxFKbs2TG7ATl/arcgis/rest/services/Centralina_Webmap_Data/FeatureServer
- Layer: `Hospitals` (`esriGeometryPoint`)
- Owner: `CentralinaEDD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
