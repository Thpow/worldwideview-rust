# Port Authority of NY & NJ Facilities — Port facility

WorldWideView Rust data-source package for `arcgis.0406b6d1c2aa.l1`.

ArcGIS FeatureServer layer 'Port facility' from 'Port Authority of NY & NJ Facilities'. To show the location of Port Authority of New York and New Jersey facilities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0406b6d1c2aa44869e4eddd190cc3c6c
- Service: https://services1.arcgis.com/8cuieNI8NbqQZQVJ/arcgis/rest/services/Reg_PANYNJ_facilities/FeatureServer
- Layer: `Port facility` (`esriGeometryPolygon`)
- Owner: `nycem_adminpub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
