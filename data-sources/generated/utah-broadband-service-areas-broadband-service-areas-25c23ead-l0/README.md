# Utah Broadband Service Areas

WorldWideView Rust data-source package for `arcgis.25c23ead840e.l0`.

ArcGIS FeatureServer layer 'Broadband Service Areas' from 'Utah Broadband Service Areas'. Residential broadband service areas based on provider, technology, and max advertised speeds

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25c23ead840e492a97dac6e117df72d8
- Service: https://services.arcgis.com/j195B8Fn38z3xQw8/arcgis/rest/services/all_record_hexes_dissolved/FeatureServer
- Layer: `Broadband Service Areas` (`esriGeometryPolygon`)
- Owner: `Jake.Adams@UGRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
