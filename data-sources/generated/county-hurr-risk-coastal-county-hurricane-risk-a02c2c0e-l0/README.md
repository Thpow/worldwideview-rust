# County Hurr Risk — Coastal County Hurricane Risk

WorldWideView Rust data-source package for `arcgis.a02c2c0e9646.l0`.

ArcGIS FeatureServer layer 'Coastal County Hurricane Risk' from 'County_Hurr_Risk'. The hurricane risk index is simply the product of the cumulative hurricane strikes per coastal county and the CDC Overall Social Vulnerability Index (SVI) for the given county. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a02c2c0e964648a2b74a77fe1f919669
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/County_Hurr_Risk/FeatureServer
- Layer: `Coastal County Hurricane Risk` (`esriGeometryPolygon`)
- Owner: `FEMA_MAC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
