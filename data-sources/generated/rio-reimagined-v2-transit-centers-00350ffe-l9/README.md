# Rio Reimagined — Transit Centers

WorldWideView Rust data-source package for `arcgis.00350ffee247.l9`.

ArcGIS FeatureServer layer 'Transit Centers' from 'Rio_Reimagined_v2'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00350ffee24742e3b78affa41a4c4797
- Service: https://services2.arcgis.com/S5d6CWOTC6u65yob/arcgis/rest/services/Rio_Reimagined_v2/FeatureServer
- Layer: `Transit Centers` (`esriGeometryPoint`)
- Owner: `jason.getz@kimley-horn.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
