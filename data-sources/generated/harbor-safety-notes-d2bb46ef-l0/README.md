# Harbor Safety — Notes

WorldWideView Rust data-source package for `arcgis.d2bb46ef4c46.l0`.

ArcGIS FeatureServer layer 'Notes' from 'Harbor Safety'. Harbor Safety layers. Ladders, Life Rings, Fire Extinguishers and Fire Hoses, and Sewer Pumpouts which isn't really safety in the immediate sense but over a lifetime good hygienic practices do provide safety and comfort to a meaningful life.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d2bb46ef4c464d439c325c00a7ecee1a
- Service: https://services7.arcgis.com/EozEvrS4g3SEhtG3/arcgis/rest/services/Safety/FeatureServer
- Layer: `Notes` (`esriGeometryPoint`)
- Owner: `joshua.houston.cityofsitka`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
