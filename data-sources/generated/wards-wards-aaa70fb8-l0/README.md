# Wards (Kitchener GIS)

WorldWideView Rust data-source package for `arcgis.aaa70fb87830.l0`.

ArcGIS FeatureServer layer 'Wards' from 'Wards'. Wards (Update Frequency: Daily) Summary: Ward Boundaries for the City of Kitchener.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aaa70fb878304de4ba244f12c5447016
- Service: https://services1.arcgis.com/qAo1OsXi67t7XgmS/arcgis/rest/services/Wards/FeatureServer
- Layer: `Wards` (`esriGeometryPolygon`)
- Owner: `KitchenerGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
