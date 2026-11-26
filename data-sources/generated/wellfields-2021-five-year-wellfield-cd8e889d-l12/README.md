# Wellfields 2021 — Five Year Wellfield

WorldWideView Rust data-source package for `arcgis.cd8e889dbacd.l12`.

ArcGIS FeatureServer layer 'Five_Year_Wellfield' from 'Wellfields 2021'. Wellfield Protection Areas of Marion County Indiana as of 1/1/2022.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd8e889dbacd45719e2d010dfeea15c2
- Service: https://services6.arcgis.com/NEMwyqEkTPqdwvOK/arcgis/rest/services/2021_1_and_5_year_wellfields/FeatureServer
- Layer: `Five_Year_Wellfield` (`esriGeometryPolygon`)
- Owner: `MCWEC_Marion`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
