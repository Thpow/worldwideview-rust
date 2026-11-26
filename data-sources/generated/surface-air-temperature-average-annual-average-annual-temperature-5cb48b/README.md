# Surface Air Temperature (Average Annual) — Average Annual Temperature

WorldWideView Rust data-source package for `arcgis.5cb48b16b539.l0`.

ArcGIS FeatureServer layer 'Average Annual Temperature' from 'Surface Air Temperature (Average Annual)'. Explore Earth’s mean surface air temperature averaged from 1981 to 2010 as calculated by the Copernicus Climate Change Service.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5cb48b16b53940ff8248f521fd80738c
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Average_Annual_Temperature/FeatureServer
- Layer: `Average Annual Temperature` (`esriGeometryPolygon`)
- Owner: `mm.sappleton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
