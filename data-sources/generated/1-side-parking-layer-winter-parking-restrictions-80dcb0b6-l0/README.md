# 1-Side Parking Layer — Winter Parking Restrictions

WorldWideView Rust data-source package for `arcgis.80dcb0b6b4ff.l0`.

ArcGIS FeatureServer layer 'Winter Parking Restrictions' from '1-Side Parking Layer'. Layers describe various parking scenarios depending on snow conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80dcb0b6b4ff424aaebc7c7c3b73b8d8
- Service: https://services1.arcgis.com/9meaaHE3uiba0zr8/arcgis/rest/services/WinterParking/FeatureServer
- Layer: `Winter Parking Restrictions` (`esriGeometryPolyline`)
- Owner: `Thomas.Wrede@ci.stpaul.mn.us_stpaul`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
