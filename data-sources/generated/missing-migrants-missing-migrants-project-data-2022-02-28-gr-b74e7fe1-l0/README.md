# Missing Migrants (Missing Migrants Project)

WorldWideView Rust data-source package for `arcgis.b74e7fe1cc61.l0`.

ArcGIS FeatureServer layer 'data_2022_02_28_gr' from 'Missing Migrants (Missing Migrants Project)'. Data on incidents involving migrants, including refugees and asylum-seekers, who have died or gone missing in the process of migration towards an international destination.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b74e7fe1cc614ec9b549e5b0ec3fd1ca
- Service: https://services7.arcgis.com/IyvyFk20mB7Wpc95/arcgis/rest/services/SDG_10_-_Missing_Migrants_(Missing_Migrants_Project)_parent_view/FeatureServer
- Layer: `data_2022_02_28_gr` (`esriGeometryPoint`)
- Owner: `sdgs.today`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
