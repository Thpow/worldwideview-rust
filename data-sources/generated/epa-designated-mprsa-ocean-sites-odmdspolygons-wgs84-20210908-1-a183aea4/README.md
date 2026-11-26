# EPA-Designated MPRSA Ocean Sites

WorldWideView Rust data-source package for `arcgis.a183aea47781.l0`.

ArcGIS FeatureServer layer 'ODMDSpolygons_wgs84_20210908_1' from 'EPA-Designated MPRSA Ocean Sites'. Site boundaries of ocean sites designated by the U.S. Environmental Protection Agency under the Marine Protection, Research, and Sanctuaries Act.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a183aea47781468382b4b612c672bba8
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/ODMDSpolygons_wgs84_20201102_v2/FeatureServer
- Layer: `ODMDSpolygons_wgs84_20210908_1` (`esriGeometryPolygon`)
- Owner: `smccrory_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
