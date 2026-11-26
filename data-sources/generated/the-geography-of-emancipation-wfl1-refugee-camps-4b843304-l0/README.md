# The Geography of Emancipation — Refugee Camps

WorldWideView Rust data-source package for `arcgis.4b8433049be2.l0`.

ArcGIS FeatureServer layer 'Refugee_Camps' from 'The Geography of Emancipation_WFL1'. This map helps explain the geographic nature of Emancipation during the American Civil War.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4b8433049be24c188873714a4afd7ef1
- Service: https://services1.arcgis.com/TQSFiGYN0xveoERF/arcgis/rest/services/The_Geography_of_Emancipation_WFL1/FeatureServer
- Layer: `Refugee_Camps` (`esriGeometryPoint`)
- Owner: `chris.bunin_vga`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
