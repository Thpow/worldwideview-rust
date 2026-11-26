# Oil and Gas Fields (bgootee uagis)

WorldWideView Rust data-source package for `arcgis.4eb032a5f090.l2`.

ArcGIS FeatureServer layer 'Oil and Gas Fields' from 'Oil and Gas Fields'. Known oil and gas fields in Arizona, including oil, gas, helium, and carbon dioxide. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4eb032a5f09040678d7a48ff097da36e
- Service: https://services1.arcgis.com/Ezk9fcjSUkeadg6u/arcgis/rest/services/Oil_and_Gas_Fields/FeatureServer
- Layer: `Oil and Gas Fields` (`esriGeometryPolygon`)
- Owner: `bgootee_uagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
