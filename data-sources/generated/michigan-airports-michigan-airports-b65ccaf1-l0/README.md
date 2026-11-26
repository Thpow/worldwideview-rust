# Michigan Airports

WorldWideView Rust data-source package for `arcgis.b65ccaf1cacf.l0`.

ArcGIS FeatureServer layer 'Michigan_Airports' from 'Michigan_Airports'. All Airports and Helipads in the state of Michigan.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b65ccaf1cacf4866abec68da783c2ffb
- Service: https://services5.arcgis.com/ZqUZ99cjRiEOyN05/arcgis/rest/services/Michigan_Airports/FeatureServer
- Layer: `Michigan_Airports` (`esriGeometryPoint`)
- Owner: `msp.seocgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
