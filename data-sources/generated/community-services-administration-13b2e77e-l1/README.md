# Community Services — Administration

WorldWideView Rust data-source package for `arcgis.13b2e77e390f.l1`.

ArcGIS FeatureServer layer 'Administration' from 'Community Services'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13b2e77e390f4d1b998dd3213b2b1f3d
- Service: https://services3.arcgis.com/ibMYx98GZWvMOYMm/arcgis/rest/services/Community_Services/FeatureServer
- Layer: `Administration` (`esriGeometryPoint`)
- Owner: `gis_george`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
