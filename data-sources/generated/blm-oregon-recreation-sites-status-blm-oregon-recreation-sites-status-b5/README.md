# BLM Oregon Recreation Sites Status: BLM Oregon Recreation Sites Status

WorldWideView Rust data-source package for `arcgis.b5ef3fb2f312.l0`.

ArcGIS FeatureServer layer 'BLM Oregon Recreation Sites Status' from 'BLM Oregon Recreation Sites Status'. These point locations represent the current status of Oregon BLM recreation sites: Open, Reduced Services and Closed. Additional attributes include recreation site name, site type, BLM District and FIeld Office name and relevant URL, if available.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b5ef3fb2f312471f818a713a9fbb9201
- Service: https://services1.arcgis.com/KbxwQRRfWyEYLgp4/arcgis/rest/services/OregonRecreationStatusWebmap20210428/FeatureServer
- Layer: `BLM Oregon Recreation Sites Status` (`esriGeometryPoint`)
- Owner: `mrall@blm.gov_BLM_EGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
