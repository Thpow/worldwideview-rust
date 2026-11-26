# Drinking Water Sources — Active Surface Water Systems

WorldWideView Rust data-source package for `arcgis.a551c11cb610.l0`.

ArcGIS FeatureServer layer 'Active Surface Water Systems' from 'Drinking Water Sources'. These layers comprise active and inactive permits for public water utilities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a551c11cb6104698b142ebcd13f008dc
- Service: https://mercator.env.nm.gov/server/rest/services/dwb/drinking_water_sources/FeatureServer
- Layer: `Active Surface Water Systems` (`esriGeometryPoint`)
- Owner: `cenobite`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
