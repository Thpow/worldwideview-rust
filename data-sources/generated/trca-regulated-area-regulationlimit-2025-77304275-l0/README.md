# TRCA Regulated Area — Regulation Limit 2025

WorldWideView Rust data-source package for `arcgis.77304275d021.l0`.

ArcGIS FeatureServer layer 'RegulationLimit_2025' from 'TRCA_Regulated_Area'. The data depicts regulated areas within the Toronto and Region Conservation Authority (TRCA) area of jurisdiction and is governed by paragraph 2 of subsection 28 (1) of the Conservation Authorities Act and section 4 of Ontario Regulation 41/24: Prohibited Activities, Exemptions and Permits. Some regulated features may not appear in the data. In the

- ArcGIS item: https://www.arcgis.com/home/item.html?id=77304275d0214ca99d146248f4b2baa5
- Service: https://services1.arcgis.com/d0ZCwU7eGKVeNiEE/arcgis/rest/services/TRCA_Regulation_Limit2/FeatureServer
- Layer: `RegulationLimit_2025` (`esriGeometryPolygon`)
- Owner: `trca.S.Ling`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
