# Noise Contours

WorldWideView Rust data-source package for `arcgis.74d02008b320.l0`.

ArcGIS FeatureServer layer 'Noise_Contours' from 'Noise Contours'. A study conducted for the Fort Smith Regional Airport to show the effects of jet engine noise from military aircraft on the surrounding area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=74d02008b320458ea86ff9ed9140977e
- Service: https://services6.arcgis.com/L7G7UyFFygxBTZ4E/arcgis/rest/services/Noise_Contours/FeatureServer
- Layer: `Noise_Contours` (`esriGeometryPolyline`)
- Owner: `jfears_fsm_ar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
