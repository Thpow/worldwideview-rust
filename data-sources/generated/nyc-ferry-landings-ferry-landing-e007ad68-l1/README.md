# NYC Ferry Landings — Ferry landing

WorldWideView Rust data-source package for `arcgis.e007ad68889e.l1`.

ArcGIS FeatureServer layer 'Ferry landing' from 'NYC Ferry Landings '. Ferry landings in the New York City Harbor area. Includes landings designated for maritime evacuation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e007ad68889e4ef19b3a2747de501214
- Service: https://services1.arcgis.com/8cuieNI8NbqQZQVJ/arcgis/rest/services/NYC_Ferry_Landings_view/FeatureServer
- Layer: `Ferry landing` (`esriGeometryPoint`)
- Owner: `nycem_adminpub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
