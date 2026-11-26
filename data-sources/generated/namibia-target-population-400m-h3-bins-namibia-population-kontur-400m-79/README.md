# Namibia - Target Population (400m H3 bins) — Namibia Population Kontur 400m

WorldWideView Rust data-source package for `arcgis.79ef3ebc2f69.l5`.

ArcGIS FeatureServer layer 'Namibia_Population_Kontur_400m' from 'Namibia - Target Population (400m H3 bins)'. This dataset was compiled by Abt using a combination of data from World Pop and the Humanitarian Data Exchange. Population Density for 400m H3 Hexagons: https://data.humdata.org/dataset/kontur-population-namibia. Namibia 100m Age Structures (2020); https://hub.worldpop.org/geodata/summary?id=50480. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=79ef3ebc2f694072b8e0cfd427db6472
- Service: https://services8.arcgis.com/HVEyfSpNLQCFKGfp/arcgis/rest/services/Estimated_Target_Population_Males_Aged_15_Up/FeatureServer
- Layer: `Namibia_Population_Kontur_400m` (`esriGeometryPolygon`)
- Owner: `rylee_wrenner_abt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
