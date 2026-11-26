# Onshore Windfarms — Operational

WorldWideView Rust data-source package for `arcgis.827a642ad5e7.l0`.

ArcGIS FeatureServer layer 'Operational' from 'Onshore_Windfarms'. The locations of all onshore constructed, consented, in planning and under construction wind farms within the UK

- ArcGIS item: https://www.arcgis.com/home/item.html?id=827a642ad5e741e5bb7f5c3993b568d8
- Service: https://services.arcgis.com/RkRiuS2fUE4f2ixu/arcgis/rest/services/Onshore_Windfarms/FeatureServer
- Layer: `Operational` (`esriGeometryPoint`)
- Owner: `asampson@esriuk.com_EsriUK_Training`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
