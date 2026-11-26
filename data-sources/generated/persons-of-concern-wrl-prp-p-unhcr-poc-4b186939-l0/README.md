# Persons of Concern — wrl prp p unhcr PoC

WorldWideView Rust data-source package for `arcgis.4b1869393bb7.l0`.

ArcGIS FeatureServer layer 'wrl_prp_p_unhcr_PoC' from 'Persons of Concern'. This layer tells part of the incredibly complex global story of people of concern using data (2023) from the United Nations Refugee Agency.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4b1869393bb748fa92e3e8d6e981c2dc
- Service: https://gis.unhcr.org/arcgis/rest/services/core_v2/wrl_prp_p_unhcr_PoC/FeatureServer
- Layer: `wrl_prp_p_unhcr_PoC` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
