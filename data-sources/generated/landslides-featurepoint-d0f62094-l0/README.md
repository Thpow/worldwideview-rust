# Landslides — Feature Point

WorldWideView Rust data-source package for `arcgis.d0f620946ee2.l0`.

ArcGIS FeatureServer layer 'FeaturePoint' from 'Landslides'. The term landslides here encompasses many types of mass movement features including rock falls, slides, topples, debris flows, and earth slides. Landslide features range in size from small localized slides a few tens of feet across to complexes of many large slide blocks miles wide. In 2015 AZGS began compiling statewide landslide data to update th

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0f620946ee24673a6071e93ad8ace10
- Service: https://services1.arcgis.com/Ezk9fcjSUkeadg6u/arcgis/rest/services/Landslides/FeatureServer
- Layer: `FeaturePoint` (`esriGeometryPoint`)
- Owner: `lbookman_uagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
