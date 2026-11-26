# EVChargers (msbarrett74)

WorldWideView Rust data-source package for `arcgis.7b87128067d6.l0`.

ArcGIS FeatureServer layer 'EVChargers' from 'EVChargers'. Locations of electric vehicle charging stations in Woburn, MA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7b87128067d64cf1ad022cf235bffe9c
- Service: https://services1.arcgis.com/ePzCWD2awZlZQ5jd/arcgis/rest/services/EVChargers/FeatureServer
- Layer: `EVChargers` (`esriGeometryPoint`)
- Owner: `msbarrett74`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
