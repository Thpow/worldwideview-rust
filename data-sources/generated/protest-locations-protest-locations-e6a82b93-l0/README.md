# Protest Locations (dcantor pdxedu)

WorldWideView Rust data-source package for `arcgis.e6a82b936344.l0`.

ArcGIS FeatureServer layer 'Protest Locations' from 'Protest Locations'. Locations of 2020 Protests in Portland, OR. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e6a82b936344448f84f3f20e3958fb69
- Service: https://services2.arcgis.com/6Miy5NqQWjMYTGFY/arcgis/rest/services/Protest_Locations/FeatureServer
- Layer: `Protest Locations` (`esriGeometryPoint`)
- Owner: `dcantor_pdxedu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
