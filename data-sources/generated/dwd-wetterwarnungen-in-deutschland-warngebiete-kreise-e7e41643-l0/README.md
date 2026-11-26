# DWD Wetterwarnungen in Deutschland — Warngebiete Kreise

WorldWideView Rust data-source package for `arcgis.e7e416431928.l0`.

ArcGIS FeatureServer layer 'Warngebiete_Kreise' from 'DWD Wetterwarnungen in Deutschland'. Wetterwarnungen auf Gemeindeebene bereitgestellt durch den Deutschen Wetterdienst (DWD).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e7e4164319284754a9f72f0c956efb40
- Service: https://services2.arcgis.com/jUpNdisbWqRpMo35/arcgis/rest/services/aea519/FeatureServer
- Layer: `Warngebiete_Kreise` (`esriGeometryPolygon`)
- Owner: `esri_DE_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
