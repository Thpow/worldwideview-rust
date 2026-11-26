# DOC Ecosystem Management Units

WorldWideView Rust data-source package for `arcgis.d05b339389f9.l0`.

ArcGIS FeatureServer layer 'DOC Ecosystem Management Units' from 'DOC Ecosystem Management Units'. DOC Ecosystem Management Units cover areas of public conservation land identified by DOC as sites that represent a full range of New Zealand ecosystems.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d05b339389f94546aa7c13eb22d82ad0
- Service: https://services1.arcgis.com/3JjYDyG3oajxU6HO/arcgis/rest/services/DOC_Ecosystems_Management_Units/FeatureServer
- Layer: `DOC Ecosystem Management Units` (`esriGeometryPolygon`)
- Owner: `DOC_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
