# Deforestation Fronts 2020 — Deforestation Fronts

WorldWideView Rust data-source package for `arcgis.49eac25e3b39.l0`.

ArcGIS FeatureServer layer 'Deforestation Fronts' from 'Deforestation Fronts 2020'. WWF Global Deforestation Fronts based on remote sensing data series from Terra-i for Latin America, Africa, Asia and Oceania for the period from 2004 to 2017.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49eac25e3b394131af3f50ed3cd9a485
- Service: https://services1.arcgis.com/RTK5Unh1Z71JKIiR/arcgis/rest/services/Deforestation_Fronts_2020/FeatureServer
- Layer: `Deforestation Fronts` (`esriGeometryPolygon`)
- Owner: `WWF_Globil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
