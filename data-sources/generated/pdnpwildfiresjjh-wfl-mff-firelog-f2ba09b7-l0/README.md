# PDNP Wildfiresjjh WFL — MFF FireLog

WorldWideView Rust data-source package for `arcgis.f2ba09b773ca.l0`.

ArcGIS FeatureServer layer 'MFF_FireLog' from 'PDNPWildfiresjjh_WFL'. Web map showing point locations of PDNP wildfires from 1978 - 2008 and burn scar areas as mapped by United Utilities and the PDNP Fire Operations Group in 2003.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2ba09b773ca40f59761ddd07dac4d67
- Service: https://services1.arcgis.com/SfF67lOzKAmtSACX/arcgis/rest/services/PDNPWildfiresjjh_WFL/FeatureServer
- Layer: `MFF_FireLog` (`esriGeometryPoint`)
- Owner: `Jonny.Huck`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
