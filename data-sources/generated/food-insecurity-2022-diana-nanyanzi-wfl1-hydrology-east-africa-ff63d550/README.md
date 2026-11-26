# Food Insecurity 2022 Diana Nanyanzi — Hydrology East Africa

WorldWideView Rust data-source package for `arcgis.ff63d550f033.l0`.

ArcGIS FeatureServer layer 'Hydrology_East_Africa' from 'Food Insecurity 2022 Diana Nanyanzi_WFL1'. This map shows Famine Early Warning Systems Network (FEWSNET) acute food insecurity classifications by sub-national administrative unit across East Africa for 2022, using the standard Integrated Food Security Phase Classification (IPC) color scheme. Phase 3 Crisis and Phase 4 Emergency areas are shown in orange, and red respectively.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff63d550f0334adcaa7d761d479f996d
- Service: https://services1.arcgis.com/HmwnYiJTBZ4UkySc/arcgis/rest/services/Food_Insecurity_2022_Diana_Nanyanzi_WFL1/FeatureServer
- Layer: `Hydrology_East_Africa` (`esriGeometryPolygon`)
- Owner: `dnanyanz@andrew.cmu.edu_CarnegieMellon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
