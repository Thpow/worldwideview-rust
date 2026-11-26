# Streets (MMount2123)

WorldWideView Rust data-source package for `arcgis.d35410a5e00e.l11`.

ArcGIS FeatureServer layer 'Streets' from 'Streets'. Segmented road centerline file created for the purpose of geocoding within 911 dispatch mapping applications and used for the purposes of directing first responders to emergency calls. Data initially created by City of Tulsa. INCOG contracted to keep the file up to date starting in July of 2010.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d35410a5e00e42b0a1621b624eea23f2
- Service: https://services1.arcgis.com/VJvqwZ3JnU52C9ua/arcgis/rest/services/Streets/FeatureServer
- Layer: `Streets` (`esriGeometryPolyline`)
- Owner: `MMount2123`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
