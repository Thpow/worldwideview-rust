# Alternative Fueling Stations

WorldWideView Rust data-source package for `arcgis.9010c04bcdf8.l0`.

ArcGIS FeatureServer layer 'Alternative Fueling Stations' from 'Alternative Fueling Stations'. The Alternative Fueling Station dataset helps fleet managers and drivers of alternative fuel vehicles find stations that offer biodiesel (B20 and above), electric vehicle charging, ethanol (E85), hydrogen, natural gas (compressed and liquefied), and propane (LPG).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9010c04bcdf84c36abb74e98778af579
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/Alternative_Fueling_Stations/FeatureServer
- Layer: `Alternative Fueling Stations` (`esriGeometryPoint`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
