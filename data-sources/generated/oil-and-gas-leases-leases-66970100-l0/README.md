# Oil and Gas Leases: Leases

WorldWideView Rust data-source package for `arcgis.66970100423e.l0`.

ArcGIS FeatureServer layer 'Leases' from 'Oil and Gas Leases'. Oil and gas leases in Kansas. These points represent areas where landowners have leased mineral rights for exploration, drilling, and production of oil and gas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=66970100423e4363bd89416349426a30
- Service: https://services2.arcgis.com/ZOdjAzAQ2B0f85zi/arcgis/rest/services/Leases/FeatureServer
- Layer: `Leases` (`esriGeometryPoint`)
- Owner: `KS_Geological_Survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
