# Supply Chain Ports — SupplyChain Infrastructure

WorldWideView Rust data-source package for `arcgis.6ae7235b9991.l0`.

ArcGIS FeatureServer layer 'SupplyChain_DBO_Infrastructure' from 'Supply_Chain_Ports'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ae7235b99914fe293dd56a83b19c2fa
- Service: https://maps.sdmi.lsu.edu/server/rest/services/Hosted/Supply_Chain_Ports/FeatureServer
- Layer: `SupplyChain_DBO_Infrastructure` (`esriGeometryPoint`)
- Owner: `Andrew.Gray_GOHSEP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
