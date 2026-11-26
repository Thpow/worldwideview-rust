# NYC Neighborhood Tabulation Areas — Neighborhood tabulation area

WorldWideView Rust data-source package for `arcgis.e33605930967.l0`.

ArcGIS FeatureServer layer 'Neighborhood tabulation area' from 'NYC Neighborhood Tabulation Areas'. Neighborhood tabulation areas (NTA) created by DCP's Population Division. NTAs are comprised of census tracts grouped by neighborhood.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3360593096746a28925e9af445ee4db
- Service: https://services1.arcgis.com/8cuieNI8NbqQZQVJ/arcgis/rest/services/DCP_NTA/FeatureServer
- Layer: `Neighborhood tabulation area` (`esriGeometryPolygon`)
- Owner: `nycem_adminpub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
