# AZ Funding View ( ) — Projects

WorldWideView Rust data-source package for `arcgis.555e034b392f.l0`.

ArcGIS FeatureServer layer 'Projects' from 'AZ Funding View (v2)'. Authoritative hosted view of broadband-funded project areas and related program details used in the Arizona Broadband Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=555e034b392f4b8580243ce5dbd39465
- Service: https://services7.arcgis.com/qC17rByPyj7HLuIV/arcgis/rest/services/AZ_Funding_View/FeatureServer
- Layer: `Projects` (`esriGeometryPolygon`)
- Owner: `ConnectAllAZ_Creator`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
