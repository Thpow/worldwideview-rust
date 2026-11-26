# Clints Well

WorldWideView Rust data-source package for `arcgis.17b92de4ba90.l0`.

ArcGIS FeatureServer layer 'ClintsWell' from 'Clints Well'. A tornado that occurred near Clints Well Arizona on October 06, 2010.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=17b92de4ba904ef9bb35cb6af3995f66
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/ClintsWell/FeatureServer
- Layer: `ClintsWell` (`esriGeometryPoint`)
- Owner: `NWS.FGZ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
