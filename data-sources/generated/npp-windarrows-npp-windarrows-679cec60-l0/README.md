# NPP WindArrows

WorldWideView Rust data-source package for `arcgis.679cec607a9b.l0`.

ArcGIS FeatureServer layer 'NPP_WindArrows' from 'NPP_WindArrows'. This layer displays wind arrows from the nuclear plant toward downstream areas. This is to be used as a reference only and does not reflect any current or forecast weather data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=679cec607a9b40fc933af4c8c92ce26f
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/NPP_WindArrows/FeatureServer
- Layer: `NPP_WindArrows` (`esriGeometryPolyline`)
- Owner: `FEMA_HQ_Preparedness_REPP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
