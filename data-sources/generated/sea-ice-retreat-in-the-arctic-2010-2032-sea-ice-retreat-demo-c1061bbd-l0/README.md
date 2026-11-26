# sea ice retreat demo (am316 ricegis)

WorldWideView Rust data-source package for `arcgis.c1061bbd2b28.l0`.

ArcGIS FeatureServer layer 'sea_ice_retreat_demo' from 'Sea Ice Retreat In the Arctic 2010-2032'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c1061bbd2b284d5bbdf4b64bbd5b1e16
- Service: https://services1.arcgis.com/d4npRwdPs3CyJzig/arcgis/rest/services/sea_ice_retreat_demo/FeatureServer
- Layer: `sea_ice_retreat_demo` (`esriGeometryPolygon`)
- Owner: `am316_ricegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
