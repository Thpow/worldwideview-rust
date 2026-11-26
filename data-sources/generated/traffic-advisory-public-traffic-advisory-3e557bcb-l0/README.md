# Traffic Advisory public — Traffic Advisory

WorldWideView Rust data-source package for `arcgis.3e557bcb981a.l0`.

ArcGIS FeatureServer layer 'Traffic_Advisory' from 'Traffic_Advisory_public'. Locations of roads within unincorporated Monterey County, CA that are under traffic advisory, according to Monterey County RMA-Public Works.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e557bcb981a47408e06f766a3f757f7
- Service: https://services2.arcgis.com/nOGTdfb4kF4dZljH/arcgis/rest/services/Traffic_Advisory_public/FeatureServer
- Layer: `Traffic_Advisory` (`esriGeometryPoint`)
- Owner: `JackieEstrada6`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
