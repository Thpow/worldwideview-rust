# Coal Mine Information System Features — Mine Entries

WorldWideView Rust data-source package for `arcgis.f34df4a7718b.l0`.

ArcGIS FeatureServer layer 'Mine Entries' from 'Coal Mine Information System Features'. Shows the location of coal mines in Indiana.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f34df4a7718b4d4bb899d484a8881966
- Service: https://gisdata.in.gov/server/rest/services/Hosted/CMIS_1/FeatureServer
- Layer: `Mine Entries` (`esriGeometryPoint`)
- Owner: `dnrgis_indnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
